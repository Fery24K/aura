//! Host copies of memory the GPU owns outside the title's alias pool
//! (`crate::shadow`'s owned copies), placed in heaps shared by many.
//!
//! Each such copy was a committed buffer of its own. Making one is a call
//! into the kernel, 1 to 3 ms on an RTX 5060, on the title's render thread
//! that binds the view asking for it. A frame reset made about 210 of them
//! in one frame (190 to 370 ms of the reset's stall), and the world's entry
//! 2,320 (640 ms). Placing a buffer in a heap made already takes
//! microseconds.
//!
//! A copy is placed at the next free offset of the heap made last, and a
//! range is never placed twice: a heap is zeroed when it is made, so a copy
//! starts with zeroed bytes, as a committed buffer did. When a copy does not
//! fit, a new heap is made and the last one is let go here: each placed copy
//! holds its heap (`crate::poolheap::hold`), so a heap goes with the last
//! copy in it, after the card is done with that copy. A copy larger than
//! [`LARGEST`] is committed as before, and so is one whose heap or placement
//! the host refuses.
//!
//! **What heaps keep.** A copy that lives on keeps its whole heap, with the
//! ranges of copies gone before it. So the bytes of the copies alive
//! (`Counts::live`) and of the heaps they keep (`Counts::kept`) are
//! counted, and a heap is made only while the heaps kept, with it, stay
//! within twice the copies alive and [`SLACK`] ([`may_grow`]). Past that a
//! copy is committed on its own until copies are let go. So the heaps
//! kept never pass twice the most bytes of copies alive at once, the slack
//! and the heap being filled; a committed buffer each kept the bytes alive.
//!
//! **Ranges placed again** (AURA, from vodka 0.7.7; `LARP_COPY_SLAB_REUSE`,
//! on). In the card's memory a range freed is given to a later copy
//! ([`Reuse`]): the buffer carries a tag whose last release, with the
//! buffer's, gives the range back once every submission running then has
//! finished, and a range placed before is zeroed on the copy queue ahead of
//! every list that can use it (`Host::flush_slab_zeros`). On a 6 GB card the
//! ranges never placed again held 458 MB of 888. The PC-side heaps
//! ([`SHARED`]), and the card's with the switch off, work as above.

use std::collections::BTreeMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::{AcqRel, Acquire, Relaxed, Release}};
use std::sync::{Arc, Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::{
    D3D12_HEAP_DESC, D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS, D3D12_HEAP_PROPERTIES,
    D3D12_HEAP_TYPE_DEFAULT, ID3D12Heap, ID3D12Resource,
};
use windows::core::{GUID, HRESULT, IUnknown, IUnknown_Vtbl, Interface};

/// The bytes of a heap. AURA: 4 MB, vodka 0.7.7's slab size, was 16: one copy that lives on
/// keeps its whole heap, and on a 6 GB card the heaps kept 720 MB for 436 MB of copies alive.
const HEAP: u64 = 4 << 20;
/// The largest copy placed: one heap holds 4 of them at least.
const LARGEST: u64 = 1 << 20;
/// A buffer's placement alignment.
const ALIGN: u64 = 1 << 16;
/// What the heaps kept may hold past twice the copies alive.
const SLACK: u64 = 64 << 20;

/// The bytes of copies placed and alive, and of the heaps that hold them
/// (with the one placed in now).
#[derive(Default)]
struct Counts {
    live: AtomicU64,
    kept: AtomicU64,
}

static COUNTS: Counts = Counts {
    live: AtomicU64::new(0),
    kept: AtomicU64::new(0),
};

/// A heap's share of `Counts::kept`, given back when the last copy in it
/// and the heap's turn as the one placed in are over.
struct Book {
    counts: &'static Counts,
}

impl Drop for Book {
    fn drop(&mut self) {
        self.counts.kept.fetch_sub(HEAP, Relaxed);
    }
}

/// A copy's place: kept with the copy, it counts the copy's bytes as alive
/// and its heap as kept until the copy is let go.
pub(crate) struct Placed {
    book: Arc<Book>,
    bytes: u64,
}

impl Drop for Placed {
    fn drop(&mut self) {
        self.book.counts.live.fetch_sub(self.bytes, Relaxed);
    }
}

/// Where in a heap whose next free offset is `next` a buffer of `size`
/// bytes goes (the offset, and the next free one after it); `None` if it
/// does not fit.
fn fit(next: u64, size: u64) -> Option<(u64, u64)> {
    let at = next.checked_next_multiple_of(ALIGN)?;
    let end = at.checked_add(size.checked_next_multiple_of(ALIGN)?)?;
    (end <= HEAP).then_some((at, end))
}

/// Whether one more heap may be made for a copy of `size` bytes, with
/// `live` bytes of copies alive and `kept` bytes of heaps kept.
fn may_grow(live: u64, kept: u64, size: u64) -> bool {
    kept.saturating_add(HEAP)
        <= live
            .saturating_add(size)
            .saturating_mul(2)
            .saturating_add(SLACK)
}

/// The heap placed in now, and its next free offset.
struct Now<H> {
    heap: H,
    next: u64,
    book: Arc<Book>,
}

/// The heaps copies are placed in, of `H` (a host heap; a stand-in in the
/// tests).
struct Slabs<H> {
    counts: &'static Counts,
    now: Option<Now<H>>,
}

impl<H: Clone> Slabs<H> {
    /// A heap and an offset in it, never placed before, for a buffer of
    /// `size` bytes, made by `make` if the last does not hold it; `None`
    /// for a copy to commit on its own.
    fn place(&mut self, size: u64, make: impl FnOnce() -> Option<H>) -> Option<(H, u64, Placed)> {
        if size == 0 || size > LARGEST {
            return None;
        }
        let bytes = size.next_multiple_of(ALIGN);
        let counts = self.counts;
        if let Some(n) = self.now.as_mut()
            && let Some((at, end)) = fit(n.next, bytes)
        {
            n.next = end;
            counts.live.fetch_add(bytes, Relaxed);
            let placed = Placed {
                book: n.book.clone(),
                bytes,
            };
            return Some((n.heap.clone(), at, placed));
        }
        // The last heap is let go here: the copies in it hold it.
        self.now = None;
        if !may_grow(counts.live.load(Relaxed), counts.kept.load(Relaxed), bytes) {
            return None;
        }
        let heap = make()?;
        counts.kept.fetch_add(HEAP, Relaxed);
        let book = Arc::new(Book { counts });
        let (at, end) = fit(0, bytes)?;
        counts.live.fetch_add(bytes, Relaxed);
        let placed = Placed {
            book: book.clone(),
            bytes,
        };
        self.now = Some(Now {
            heap: heap.clone(),
            next: end,
            book,
        });
        Some((heap, at, placed))
    }
}

// The two heap types have different budgets and mapping requirements.
// Do not let system memory occupancy prevent a VRAM allocation or vice
// versa. A slab never reuses a range, so a partial copy still starts zeroed.
static SHARED_COUNTS: Counts = Counts {
    live: AtomicU64::new(0),
    kept: AtomicU64::new(0),
};
static SLABS: Mutex<Slabs<ID3D12Heap>> = Mutex::new(Slabs { counts: &COUNTS, now: None });
static SHARED: Mutex<Slabs<ID3D12Heap>> = Mutex::new(Slabs { counts: &SHARED_COUNTS, now: None });

/// Bytes of the copies alive and of the heaps kept for them, both kinds
/// (AURA: the memory summary's, to size a slot-reusing slab before one is made).
pub(crate) fn bytes() -> [u64; 2] {
    [COUNTS.live.load(Relaxed) + SHARED_COUNTS.live.load(Relaxed), COUNTS.kept.load(Relaxed) + SHARED_COUNTS.kept.load(Relaxed)]
}

/// A fresh range for an owned copy, or None to commit on its own.
fn place(size: u64) -> Option<(ID3D12Heap, u64, Placed)> {
    SLABS.lock().unwrap_or_else(|e| e.into_inner()).place(size, || make(false))
}

/// The buffer of an owned copy, in a range of its own that reads zero, or
/// None to commit it on its own.
pub(crate) fn owned_buffer(size: u64) -> Option<(ID3D12Resource, Option<Placed>)> {
    let host = crate::host::host()?;
    if reuse_on() {
        return Some((reused(size, |heap, at| host.owned_title_buffer(size, Some((heap, at))))?, None));
    }
    let (heap, offset, placed) = place(size)?;
    let buffer = host
        .owned_title_buffer(size, Some((&heap, offset)))
        .filter(|buffer| crate::poolheap::hold(buffer, &heap))?;
    Some((buffer, Some(placed)))
}

// ---- ranges placed again ----

fn reuse_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    crate::perf_flags::env_bool(&ON, "LARP_COPY_SLAB_REUSE", "reuse freed copy-slab ranges")
}

/// A heap whose freed ranges are placed again.
struct ReuseHeap<H> {
    id: u64,
    heap: H,
    /// Where the part never placed starts: it still reads zero.
    tail: u64,
    /// The freed ranges below `tail` (offset, bytes), none touching another.
    free: BTreeMap<u64, u64>,
    live: u64,
}

impl<H> ReuseHeap<H> {
    /// A place for `bytes`, and whether it was placed before: the part never
    /// placed first, then (`can_zero`) the first freed range that holds it.
    fn take(&mut self, bytes: u64, can_zero: bool) -> Option<(u64, bool)> {
        let place = if HEAP - self.tail >= bytes {
            let at = self.tail;
            self.tail += bytes;
            (at, false)
        } else {
            let (&at, &len) = self.free.iter().find(|&(_, &len)| can_zero && len >= bytes)?;
            self.free.remove(&at);
            if len > bytes {
                self.free.insert(at + bytes, len - bytes);
            }
            (at, true)
        };
        self.live += bytes;
        Some(place)
    }

    /// `[at, at + bytes)` is free again, joined with the ranges it touches.
    fn give(&mut self, mut at: u64, bytes: u64) {
        let mut len = bytes;
        if let Some((&before, &its)) = self.free.range(..at).next_back()
            && before + its == at
        {
            self.free.remove(&before);
            at = before;
            len += its;
        }
        if let Some(its) = self.free.remove(&(at + len)) {
            len += its;
        }
        self.free.insert(at, len);
        self.live -= bytes;
    }
}

struct Reuse<H> {
    heaps: Mutex<Vec<ReuseHeap<H>>>,
    counts: &'static Counts,
}

static REUSE: Reuse<ID3D12Heap> = Reuse { heaps: Mutex::new(Vec::new()), counts: &COUNTS };

impl<H: Clone> Reuse<H> {
    /// A range for `size` bytes, in the fullest heap that holds it, so that
    /// sparse ones empty; else in a new one (`make`), within [`may_grow`].
    fn allocate(&'static self, size: u64, can_zero: bool, make: impl FnOnce() -> Option<H>) -> Option<Slot<H>> {
        if size == 0 || size > LARGEST {
            return None;
        }
        let bytes = size.next_multiple_of(ALIGN);
        let counts = self.counts;
        let mut heaps = self.heaps.lock().unwrap_or_else(|e| e.into_inner());
        heaps.sort_unstable_by_key(|h| std::cmp::Reverse(h.live));
        let place = |h: &mut ReuseHeap<H>| {
            let (offset, again) = h.take(bytes, can_zero)?;
            counts.live.fetch_add(bytes, Relaxed);
            Some(Slot { of: self, heap: h.heap.clone(), id: h.id, offset, bytes, again })
        };
        if let Some(slot) = heaps.iter_mut().find_map(place) {
            return Some(slot);
        }
        if !may_grow(counts.live.load(Relaxed), counts.kept.load(Relaxed), bytes) {
            return None;
        }
        counts.kept.fetch_add(HEAP, Relaxed);
        // Not under the lock: making a heap is a call into the kernel.
        drop(heaps);
        let Some(heap) = make() else {
            counts.kept.fetch_sub(HEAP, Relaxed);
            return None;
        };
        let mut made = ReuseHeap { id: crate::host::fresh_id(), heap, tail: 0, free: BTreeMap::new(), live: 0 };
        let slot = place(&mut made);
        self.heaps.lock().unwrap_or_else(|e| e.into_inner()).push(made);
        slot
    }
}

/// A range taken, given back when dropped.
struct Slot<H: 'static> {
    of: &'static Reuse<H>,
    heap: H,
    id: u64,
    offset: u64,
    bytes: u64,
    /// Placed before: it holds a gone copy's bytes until it is zeroed.
    again: bool,
}

impl<H> Drop for Slot<H> {
    fn drop(&mut self) {
        let counts = self.of.counts;
        let mut heaps = self.of.heaps.lock().unwrap_or_else(|e| e.into_inner());
        let Some(i) = heaps.iter().position(|h| h.id == self.id) else { return };
        heaps[i].give(self.offset, self.bytes);
        counts.live.fetch_sub(self.bytes, Relaxed);
        // One empty heap is kept for what comes next.
        let gone = (heaps[i].live == 0 && heaps.iter().any(|h| h.id != self.id && h.live == 0)).then(|| heaps.swap_remove(i));
        drop(heaps);
        if gone.is_some() {
            counts.kept.fetch_sub(HEAP, Relaxed);
        }
    }
}

/// The COM object a buffer holds its [`Slot`] by: released with the buffer,
/// it retires the slot, as a submission still running may use the range.
#[repr(C)]
struct SlotTag<H: 'static> {
    methods: &'static IUnknown_Vtbl,
    refs: AtomicU32,
    slot: Slot<H>,
}

impl<H: Send + Sync> SlotTag<H> {
    const METHODS: IUnknown_Vtbl =
        IUnknown_Vtbl { QueryInterface: Self::query, AddRef: Self::add_ref, Release: Self::release };

    fn unknown(slot: Slot<H>) -> IUnknown {
        let tag = Box::new(Self { methods: &Self::METHODS, refs: AtomicU32::new(1), slot });
        // SAFETY: repr(C) with the vtable first, and one reference, ours.
        unsafe { IUnknown::from_raw(Box::into_raw(tag).cast()) }
    }

    unsafe extern "system" fn query(this: *mut c_void, iid: *const GUID, out: *mut *mut c_void) -> HRESULT {
        use windows::Win32::Foundation::{E_NOINTERFACE, E_POINTER, S_OK};
        if out.is_null() {
            return E_POINTER;
        }
        // SAFETY: COM's contract: a live tag and the caller's pointers.
        unsafe {
            if !iid.is_null() && *iid == IUnknown::IID {
                Self::add_ref(this);
                *out = this;
                return S_OK;
            }
            *out = std::ptr::null_mut();
        }
        E_NOINTERFACE
    }

    unsafe extern "system" fn add_ref(this: *mut c_void) -> u32 {
        // SAFETY: a live tag.
        unsafe { &*this.cast::<Self>() }.refs.fetch_add(1, Relaxed) + 1
    }

    unsafe extern "system" fn release(this: *mut c_void) -> u32 {
        // SAFETY: a live tag; this consumes one reference.
        let left = unsafe { &*this.cast::<Self>() }.refs.fetch_sub(1, AcqRel) - 1;
        if left == 0 {
            // SAFETY: the last reference to the box [`Self::unknown`] made.
            let tag = unsafe { Box::from_raw(this.cast::<Self>()) };
            crate::host::retire(tag.slot);
        }
        left
    }
}

/// Zeros to copy into ranges placed again ([`LARGEST`] bytes; a committed
/// buffer, made zeroed and never written).
pub(crate) fn zero_source() -> Option<&'static ID3D12Resource> {
    static ZEROS: OnceLock<Option<ID3D12Resource>> = OnceLock::new();
    ZEROS.get_or_init(|| crate::host::host()?.uav_buffer(crate::hostmem::Pool::Copies, LARGEST)).as_ref()
}

/// Buffers in ranges placed before, with their bytes, to be zeroed ahead of
/// the next submission; the flag spares the lock when there are none.
static TO_ZERO: Mutex<Vec<(ID3D12Resource, u64)>> = Mutex::new(Vec::new());
static ZEROS_WAITING: AtomicBool = AtomicBool::new(false);

pub(crate) fn zeros_waiting() -> bool {
    ZEROS_WAITING.load(Acquire)
}

pub(crate) fn take_zeros() -> Vec<(ID3D12Resource, u64)> {
    let mut waiting = TO_ZERO.lock().unwrap_or_else(|e| e.into_inner());
    ZEROS_WAITING.store(false, Release);
    std::mem::take(&mut *waiting)
}

/// The buffer `make` places in a range of [`REUSE`], holding the range until
/// it is gone; queued to be zeroed, before anyone knows it, if the range was
/// placed before.
fn reused(size: u64, make_in: impl FnOnce(&ID3D12Heap, u64) -> Option<ID3D12Resource>) -> Option<ID3D12Resource> {
    // {5A916B22-1939-4F86-A8DA-561BE265CD84}
    const KEY: GUID = GUID::from_u128(0x5a91_6b22_1939_4f86_a8da_561b_e265_cd84);
    let slot = REUSE.allocate(size, zero_source().is_some(), || make(false))?;
    let buffer = make_in(&slot.heap, slot.offset)?;
    let again = slot.again;
    let tag = SlotTag::unknown(slot);
    // SAFETY: a plain call on a live object, which takes a reference of its own.
    if let Err(e) = unsafe { buffer.SetPrivateDataInterface(&KEY, &tag) } {
        // Nothing would say when the buffer is gone: the range stays taken.
        std::mem::forget(tag);
        tracing::warn!(error = %e, "host copies: a buffer could not be made to hold its range");
        return None;
    }
    if again {
        TO_ZERO.lock().unwrap_or_else(|e| e.into_inner()).push((buffer.clone(), size));
        ZEROS_WAITING.store(true, Release);
    }
    Some(buffer)
}

/// Adapted from larpcity/larp#5400. Retain the heap on the resource
/// itself before publishing it, including when it is a staging buffer
/// whose lifetime can extend past the shadow's.
pub(crate) fn shadow_buffer(size: u64, shared: bool) -> Option<(ID3D12Resource, Option<Placed>)> {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if size == 0 || size > LARGEST || !crate::perf_flags::env_bool(&ON, "LARP_SHADOW_SLABS", "pool small shadow buffers") {
        return None;
    }
    if !shared && reuse_on() {
        let host = crate::host::host()?;
        let buffer = reused(size, |heap, at| host.uav_buffer_from(heap, at, size))?;
        crate::host::note_buffer("unordered access", &buffer, size);
        return Some((buffer, None));
    }
    let (heap, offset, placed) = if shared {
        SHARED.lock().unwrap_or_else(|e| e.into_inner()).place(size, || make(true))?
    } else {
        place(size)?
    };
    let buffer = crate::host::host()?.uav_buffer_from(&heap, offset, size)?;
    if !crate::poolheap::hold(&buffer, &heap) {
        return None;
    }
    crate::host::note_buffer(if shared { "shared" } else { "unordered access" }, &buffer, size);
    Some((buffer, Some(placed)))
}

fn properties(shared: bool) -> D3D12_HEAP_PROPERTIES {
    use windows::Win32::Graphics::Direct3D12::{
        D3D12_CPU_PAGE_PROPERTY_WRITE_BACK, D3D12_HEAP_TYPE_CUSTOM, D3D12_MEMORY_POOL_L0,
    };
    if shared {
        D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_CUSTOM,
            CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_WRITE_BACK,
            MemoryPoolPreference: D3D12_MEMORY_POOL_L0,
            ..Default::default()
        }
    } else {
        D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() }
    }
}

fn make(shared: bool) -> Option<ID3D12Heap> {
    let host = crate::host::host()?;
    let counts = if shared { &SHARED_COUNTS } else { &COUNTS };
    let desc = D3D12_HEAP_DESC {
        SizeInBytes: HEAP,
        Properties: properties(shared),
        Alignment: 0,
        Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
    };
    let mut heap: Option<ID3D12Heap> = None;
    // SAFETY: plain creation.
    let made = unsafe { host.device.CreateHeap(&desc, &mut heap) };
    let Some(heap) = made.as_ref().ok().and(heap) else {
        static SAID: [std::sync::Once; 2] = [const { std::sync::Once::new() }; 2];
        SAID[usize::from(shared)].call_once(|| {
            tracing::warn!(error = ?made.err(), shared, "host copies: no heap to place them in: each is made on its own (said once)")
        });
        return None;
    };
    crate::hostmem::heap(crate::hostmem::Pool::Copies, &heap);
    crate::host::name(&heap, || if shared { "shared buffer copies".to_owned() } else { "GPU buffer copies".to_owned() });
    tracing::debug!(
        shared,
        live_mb = counts.live.load(Relaxed) >> 20,
        kept_mb = (counts.kept.load(Relaxed) + HEAP) >> 20,
        "host copies: a heap made for buffer copies"
    );
    Some(heap)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts() -> &'static Counts {
        Box::leak(Box::default())
    }

    #[test]
    fn shared_placements_match_the_committed_buffer_mapping_and_have_their_own_budget() {
        use windows::Win32::Graphics::Direct3D12::*;
        let shared = properties(true);
        assert_eq!(shared.Type, D3D12_HEAP_TYPE_CUSTOM);
        assert_eq!(shared.CPUPageProperty, D3D12_CPU_PAGE_PROPERTY_WRITE_BACK);
        assert_eq!(shared.MemoryPoolPreference, D3D12_MEMORY_POOL_L0);
        assert_eq!(properties(false).Type, D3D12_HEAP_TYPE_DEFAULT);
        assert!(!std::ptr::eq(&COUNTS, &SHARED_COUNTS));
        assert!(shadow_buffer(0, true).is_none());
        assert!(shadow_buffer(LARGEST + 1, false).is_none());
    }

    fn reuse() -> &'static Reuse<u32> {
        Box::leak(Box::new(Reuse { heaps: Mutex::default(), counts: counts() }))
    }

    /// A range freed is placed again, and said to need zeros, once the part
    /// never placed is used up; freed neighbours join.
    #[test]
    fn freed_ranges_join_and_are_placed_again_marked_for_zeros() {
        let r = reuse();
        let mut all: Vec<_> = (0..4).map(|_| r.allocate(LARGEST, true, || Some(1)).unwrap()).collect();
        assert!(all.iter().all(|s| !s.again));
        all.drain(1..3);
        assert_eq!((r.counts.live.load(Relaxed), r.counts.kept.load(Relaxed)), (2 * LARGEST, HEAP));
        // Without zeros to copy, no range is placed again.
        assert!(r.allocate(ALIGN, false, || None).is_none());
        assert_eq!(r.counts.kept.load(Relaxed), HEAP);
        assert_eq!(r.heaps.lock().unwrap()[0].free, BTreeMap::from([(LARGEST, 2 * LARGEST)]));
        let small = r.allocate(1, true, || unreachable!()).unwrap();
        assert_eq!((small.offset, small.bytes, small.again), (LARGEST, ALIGN, true));
        drop((all, small));
        assert_eq!(r.counts.live.load(Relaxed), 0);
        // One empty heap stays.
        assert_eq!(r.counts.kept.load(Relaxed), HEAP);
    }

    /// The range goes back with the last reference to the buffer's tag.
    #[test]
    fn a_range_is_held_until_its_tag_is_gone() {
        let r = reuse();
        let tag = SlotTag::unknown(r.allocate(LARGEST, true, || Some(1)).unwrap());
        let other = tag.cast::<IUnknown>().unwrap();
        drop(tag);
        assert_eq!(r.counts.live.load(Relaxed), LARGEST);
        drop(other);
        assert_eq!(r.counts.live.load(Relaxed), 0);
    }

    /// On a card (passes without one): the range is the buffer's until D3D12 lets go of the buffer.
    #[test]
    fn a_placed_buffer_gives_its_range_back_when_it_is_gone() {
        use windows::Win32::Graphics::{Direct3D::D3D_FEATURE_LEVEL_12_0, Direct3D12::*};
        let mut device: Option<ID3D12Device> = None;
        // SAFETY: plain creations on a device of the test's own.
        unsafe {
            if D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device).is_err() {
                return;
            }
            let device = device.unwrap();
            let r: &'static Reuse<ID3D12Heap> = Box::leak(Box::new(Reuse { heaps: Mutex::default(), counts: counts() }));
            let slot = r
                .allocate(ALIGN, true, || {
                    let desc = D3D12_HEAP_DESC {
                        SizeInBytes: HEAP,
                        Properties: properties(false),
                        Alignment: 0,
                        Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
                    };
                    let mut heap = None;
                    device.CreateHeap(&desc, &mut heap).ok()?;
                    heap
                })
                .unwrap();
            let mut buffer: Option<ID3D12Resource> = None;
            device
                .CreatePlacedResource(&slot.heap, slot.offset, &crate::poolheap::buffer_desc(ALIGN), D3D12_RESOURCE_STATE_COMMON, None, &mut buffer)
                .unwrap();
            let buffer = buffer.unwrap();
            buffer.SetPrivateDataInterface(&GUID::from_u128(1), &SlotTag::unknown(slot)).unwrap();
            let other = buffer.clone();
            drop(buffer);
            assert_eq!(r.counts.live.load(Relaxed), ALIGN);
            drop(other);
            assert_eq!(r.counts.live.load(Relaxed), 0);
        }
    }

    /// The case that held 888 MB for 430 alive: one copy in seven lives long.
    /// No two copies alive ever share bytes, and the heaps stay near what is alive.
    #[test]
    fn long_lived_copies_no_longer_hold_whole_heaps() {
        let r = reuse();
        let mut alive: std::collections::VecDeque<(u32, Slot<u32>)> = Default::default();
        let mut heap = 0;
        for n in 0..60_000u32 {
            alive.retain(|(until, _)| *until > n);
            let size = ALIGN * u64::from(1 + n % 5);
            let slot = r.allocate(size, true, || { heap += 1; Some(heap) }).expect("placed");
            if n % 1_000 == 0 {
                let clash = alive.iter().any(|(_, s)| s.id == slot.id && s.offset < slot.offset + slot.bytes && slot.offset < s.offset + s.bytes);
                assert!(!clash, "two copies in one range at {n}");
            }
            alive.push_back((n + if n % 7 == 0 { 3_000 } else { 100 }, slot));
        }
        let (live, kept) = (r.counts.live.load(Relaxed), r.counts.kept.load(Relaxed));
        assert!(kept * 10 <= live * 13, "kept {kept} live {live}");
    }

    #[test]
    fn copies_are_placed_one_after_another_on_64_kib() {
        assert_eq!(fit(0, 1), Some((0, ALIGN)));
        assert_eq!(fit(ALIGN, 3 * ALIGN), Some((ALIGN, 4 * ALIGN)));
        assert_eq!(fit(ALIGN + 1, ALIGN), Some((2 * ALIGN, 3 * ALIGN)));
    }

    #[test]
    fn a_copy_that_does_not_fit_asks_for_a_new_heap() {
        assert_eq!(fit(HEAP - ALIGN, ALIGN), Some((HEAP - ALIGN, HEAP)));
        assert_eq!(fit(HEAP - ALIGN, ALIGN + 1), None);
        assert_eq!(fit(HEAP, 1), None);
        assert_eq!(fit(u64::MAX - 1, ALIGN), None);
    }

    #[test]
    fn the_largest_copy_fits_a_fresh_heap_many_times() {
        const { assert!(LARGEST <= HEAP / 4) };
        assert_eq!(fit(0, LARGEST), Some((0, LARGEST)));
    }

    #[test]
    fn copies_and_heaps_are_counted_until_let_go() {
        let c = counts();
        let mut slabs = Slabs::<u32> {
            counts: c,
            now: None,
        };
        let a = slabs.place(1, || Some(1)).unwrap();
        let b = slabs.place(ALIGN + 1, || unreachable!()).unwrap();
        assert_eq!((a.0, a.1, b.0, b.1), (1, 0, 1, ALIGN));
        assert_eq!(
            (c.live.load(Relaxed), c.kept.load(Relaxed)),
            (3 * ALIGN, HEAP)
        );
        assert!(slabs.place(LARGEST + 1, || unreachable!()).is_none());
        drop((a, b));
        assert_eq!(c.live.load(Relaxed), 0);
        // The heap placed in now is still kept.
        assert_eq!(c.kept.load(Relaxed), HEAP);
        slabs.now = None;
        assert_eq!(c.kept.load(Relaxed), 0);
    }

    /// Places 200,000 copies of 64 KiB, the `n`th let go `life(n)` copies
    /// later (never for `None`), and checks after each that the heaps kept
    /// stay within twice the most copies alive so far, the slack and the
    /// heap being filled. Returns the copies placed, those left to commit,
    /// and the bytes of copies alive and of heaps kept at the end.
    fn churn(life: impl Fn(u32) -> Option<u32>) -> (u32, u32, u64, u64) {
        let c = counts();
        let mut slabs = Slabs::<u32> {
            counts: c,
            now: None,
        };
        let mut alive: std::collections::BTreeMap<u32, Vec<Placed>> = Default::default();
        let mut forever = Vec::new();
        let (mut placed, mut committed, mut most) = (0, 0, 0);
        for n in 0..200_000u32 {
            alive.remove(&n);
            match slabs.place(ALIGN, || Some(n)) {
                Some((_, _, p)) => {
                    placed += 1;
                    match life(n) {
                        Some(l) => alive.entry(n + l.max(1)).or_default().push(p),
                        None => forever.push(p),
                    }
                }
                None => committed += 1,
            }
            let (live, kept) = (c.live.load(Relaxed), c.kept.load(Relaxed));
            most = most.max(live);
            assert!(
                kept <= 2 * most + SLACK + HEAP,
                "kept {kept} most alive {most} at {n}"
            );
        }
        (
            placed,
            committed,
            c.live.load(Relaxed),
            c.kept.load(Relaxed),
        )
    }

    /// Copies let go after a few hundred others, as a frame's are: all are
    /// placed.
    #[test]
    fn short_lived_copies_are_all_placed() {
        let (placed, committed, _, kept) = churn(|n| Some(200 + n % 300));
        assert_eq!((placed, committed), (200_000, 0));
        // At most 500 copies of one placement alive at the end, and the heap being filled.
        assert!(kept <= 500 * ALIGN + HEAP, "kept {kept}");
    }

    /// Lifetimes from one copy to about 100,000, spread: the heaps kept stay
    /// within the bound, and every copy is placed or committed.
    #[test]
    fn staggered_lifetimes_stay_within_the_bound() {
        let (placed, committed, _, _) = churn(|n| Some(n.wrapping_mul(2_654_435_761) % 100_000));
        assert_eq!(placed + committed, 200_000);
    }

    /// One copy in seven kept for good pins every heap: past the bound the
    /// rest are committed on their own, and the heaps kept stay within it.
    #[test]
    fn copies_kept_for_good_fall_back_to_their_own_buffers() {
        let (placed, committed, _, _) = churn(|n| (n % 7 != 0).then_some(300));
        assert!(
            placed > 0 && committed > 0,
            "placed {placed} committed {committed}"
        );
    }
}
