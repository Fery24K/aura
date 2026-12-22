//! AURA: the pause screen's view of the two leads, lit without the title's rays.
//!
//! The title draws the two as a scene of their own: their surfaces, then one full-screen draw for
//! each kind of material that adds up eight lights and nothing else, no light around among it. A
//! light's colour and strength are read from a table its light mixer writes on the card, and a light
//! of no strength is left out. The mixer weighs the lights marked for it against the light around
//! them, taken from the probes the title's rays fill, and a light may take its own from others of the
//! table. Where the rays find nothing there is none around, so the lights can come to nothing: the two
//! were black cut-outs on that page (GTX cards).
//!
//! Here, before the first of those draws, those of the eight lights the view names that have no
//! strength in the table get their own colour and strength there, as the mixer would leave them in
//! full light. The card itself looks whether a light has none: one the title gave any stays as it is,
//! and so does every other light of the table. Nothing is done while the title's rays run, nor with
//! `LARP_STUDIO_LIGHTS=0`.
//!
//! Each stay on the page says once in the log what the title had made of the lights and what is known
//! of them, so that a cause of another kind can be told from this one.

use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::s;

use crate::host::HostList;
use crate::program_text::Text;

/// A program's part in this.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Part {
    /// Compute: mixes the lights' colours and strengths.
    Mix,
    /// Pixel: lights one kind of material of the view with its eight lights.
    Light,
}

/// The texts of the programs' names ([`crate::program_text`]).
const MIX: Text = Text::new(23, 0xDF87_DAB1_C1D5_F7EF);
const LIGHT: Text = Text::new(27, 0x5158_7CFA_06F2_2232);

pub(crate) fn part(stage: &str, container: &[u8]) -> Option<Part> {
    match stage {
        "compute" if MIX.is_in(container) => Some(Part::Mix),
        "pixel" if LIGHT.is_in(container) => Some(Part::Light),
        _ => None,
    }
}

/// `LARP_STUDIO_LIGHTS=0` leaves the view as the title lights it.
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_STUDIO_LIGHTS").map_or(true, |v| v.trim() != "0")) && !crate::rt::rays_found()
}

/// The view's lights, and the bytes of one in its constants, where its number in the table lies.
pub(crate) const LIGHTS: usize = 8;
pub(crate) type Numbers = [u32; LIGHTS];
pub(crate) const LIGHT_BYTES: u64 = 512;
pub(crate) const NUMBER_AT: u64 = 32;
/// The bytes of a light in the mixer's records and in the table it writes.
pub(crate) const RECORD_BYTES: u64 = 128;
pub(crate) const MIXED_BYTES: u64 = 16;

/// A table the mixer wrote, in the title's memory: where, the records it was made from, and the least
/// and most it gives a light whose strength follows the exposure.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Mixed {
    pub(crate) table: u64,
    pub(crate) records: u64,
    pub(crate) len: u64,
    pub(crate) range: [f32; 2],
}

/// The last tables written, the newest first. (The title keeps a few by turns, for more than one scene.)
static MIXED: Mutex<[Mixed; 16]> = Mutex::new([Mixed { table: 0, records: 0, len: 0, range: [0.0; 2] }; 16]);

pub(crate) fn note_mixed(m: Mixed) {
    keep(&mut MIXED.lock().unwrap_or_else(|e| e.into_inner()), m);
}

fn keep(all: &mut [Mixed; 16], m: Mixed) {
    let at = all.iter().position(|old| old.table == m.table).unwrap_or(all.len() - 1);
    all[..=at].rotate_right(1);
    all[0] = m;
}

pub(crate) fn mixed(table: u64) -> Option<Mixed> {
    MIXED.lock().unwrap_or_else(|e| e.into_inner()).iter().copied().find(|m| m.table == table && table != 0)
}

/// A light as the mixer's record has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Record {
    pub(crate) colour: [f32; 3],
    pub(crate) strength: f32,
    pub(crate) flags: u32,
    pub(crate) least: f32,
    pub(crate) most: f32,
}

impl Record {
    pub(crate) fn read(bytes: &[u8; RECORD_BYTES as usize]) -> Self {
        let word = |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        let float = |at| f32::from_bits(word(at));
        Self { colour: [float(32), float(36), float(40)], strength: float(44), flags: word(64), least: float(72), most: float(76) }
    }

    /// The light as the table should have it with no light around to weigh it against: its colour and its
    /// own strength, inside the bounds the title set for it. `None` for one that is off.
    pub(crate) fn own(&self, range: [f32; 2]) -> Option<[f32; 4]> {
        const FOLLOWS_EXPOSURE: u32 = 0x100;
        const WEIGHED: u32 = 0x80;
        let within = |v: f32| if self.most >= self.least { v.clamp(self.least, self.most) } else { v };
        let strength = if self.flags & FOLLOWS_EXPOSURE != 0 {
            // The mixer gives it `range[0]` in the dark, up to `range[1]` in the light.
            self.strength * range.into_iter().find(|v| *v > 0.0).unwrap_or(1.0)
        } else if self.flags & WEIGHED == 0 {
            self.strength
        } else if self.flags & 3 == 2 {
            self.strength * within(1.0)
        } else {
            within(self.strength)
        };
        let [r, g, b] = self.colour;
        let sound = [r, g, b, strength].iter().all(|v| v.is_finite() && *v >= 0.0) && strength > 0.0 && r + g + b > 0.0;
        sound.then_some([r, g, b, strength])
    }
}

/// How long the page has been shown, what was seen to in its last frame, and what is to be said.
struct Stay {
    last: u64,
    frames: u32,
    /// The tables and lights seen to in the frame `last`.
    seen: Vec<(u64, Numbers)>,
    /// The frame a table was copied in to be read here, the lights' numbers, and what is known of them.
    looks: Vec<(u64, Numbers, String)>,
}

static STAY: Mutex<Stay> = Mutex::new(Stay { last: u64::MAX, frames: 0, seen: Vec::new(), looks: Vec::new() });
/// The page was left if it was not drawn for so many frames.
const LEFT: u64 = 30;
/// The frame of a stay whose lights are looked at, the frames after which the card is done with it, and
/// the views looked at in it.
const LOOK_AT: u32 = 10;
const DONE_AFTER: u64 = 16;
const LOOKS: usize = 4;

/// Before a draw that lights the view with the lights `numbers` of `table`: `None` if they were seen to in
/// this frame, else the place in [`back`] to copy them to first, if they are to be looked at.
pub(crate) fn enter(frame: u64, table: u64, numbers: Numbers) -> Option<Option<usize>> {
    let mut stay = STAY.lock().unwrap_or_else(|e| e.into_inner());
    let look = step(&mut stay, frame, (table, numbers))?;
    if stay.looks.last().is_some_and(|l| frame.saturating_sub(l.0) >= DONE_AFTER) {
        for (at, (_, numbers, text)) in stay.looks.drain(..).enumerate() {
            let title: Vec<String> = numbers.iter().zip(read_back(at)).map(|(n, [r, g, b, w])| format!("{n}: {r:.3} {g:.3} {b:.3} x {w:.4}")).collect();
            tracing::info!("the leads' page: the title's lights before ours (number: colour x strength) [{}] | {text}", title.join("; "));
        }
    }
    Some(look)
}

fn step(stay: &mut Stay, frame: u64, lights: (u64, Numbers)) -> Option<Option<usize>> {
    if stay.last != frame {
        stay.frames = if frame.wrapping_sub(stay.last) > LEFT { 1 } else { stay.frames.saturating_add(1) };
        stay.last = frame;
        stay.seen.clear();
    }
    if stay.seen.contains(&lights) {
        return None;
    }
    stay.seen.push(lights);
    Some((stay.frames == LOOK_AT && stay.looks.len() < LOOKS).then_some(stay.looks.len()))
}

/// The entries of the lights `numbers` were copied to the next place of [`back`] in `frame`; `text`: what is
/// known of them.
pub(crate) fn looked(frame: u64, numbers: Numbers, text: String) {
    STAY.lock().unwrap_or_else(|e| e.into_inner()).looks.push((frame, numbers, text));
}

type Entries = [[f32; 4]; LIGHTS];
const ENTRIES_BYTES: u64 = LIGHTS as u64 * MIXED_BYTES;

struct Back(ID3D12Resource, *const Entries);
// SAFETY: a free-threaded object and its mapping, which lives as long.
unsafe impl Send for Back {}
// SAFETY: as above; only ever read here.
unsafe impl Sync for Back {}

fn back() -> Option<&'static Back> {
    static BACK: OnceLock<Option<Back>> = OnceLock::new();
    BACK.get_or_init(|| {
        let buffer = crate::host::host()?.read_back_buffer(crate::hostmem::Pool::Diagnostics, LOOKS as u64 * ENTRIES_BYTES)?;
        let mut at = std::ptr::null_mut();
        // SAFETY: a read-back buffer may stay mapped.
        unsafe { buffer.Map(0, None, Some(&mut at)) }.ok()?;
        Some(Back(buffer, at.cast()))
    })
    .as_ref()
}

fn read_back(at: usize) -> Entries {
    // SAFETY: mapped as long as this, `at` below LOOKS (`step`); the card wrote it frames ago.
    back().map_or([[f32::NAN; 4]; LIGHTS], |b| unsafe { b.1.add(at).read_volatile() })
}

const SOURCE: &str = r#"
cbuffer Set : register(b0) { uint4 number[2]; float4 own[8]; };
RWStructuredBuffer<float4> mixed : register(u0);
[numthreads(8, 1, 1)]
void lights(uint i : SV_DispatchThreadID) {
    uint at = number[i >> 2][i & 3];
    // (By its bits: the compiler takes a strength that is no number for one above zero.)
    int strength = asint(mixed[at].w);
    if (own[i].w > 0.0 && (strength <= 0 || strength > 0x7f800000)) mixed[at] = own[i];
}
"#;
const WORDS: usize = LIGHTS * 5;

struct Pass {
    root: ID3D12RootSignature,
    pipeline: ID3D12PipelineState,
}

fn pass() -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    PASS.get_or_init(|| {
        let device = &crate::host::host()?.device;
        make(device).inspect_err(|e| tracing::warn!(error = %e, "no lights for the leads' page")).ok()
    })
    .as_ref()
}

fn make(device: &ID3D12Device) -> windows::core::Result<Pass> {
    let code = crate::host::compile(SOURCE, s!("lights"), s!("cs_5_1"))?;
    let root = crate::host::root_signature_from_params(
        device,
        &[crate::host::root_param_constants(0, WORDS as u32), crate::host::root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_UAV, 0)],
    )?;
    // SAFETY: the root signature and the code live through the creation.
    unsafe {
        let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
            pRootSignature: std::mem::transmute_copy(&root),
            CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
            ..Default::default()
        };
        Ok(Pass { root, pipeline: device.CreateComputePipelineState(&desc)? })
    }
}

fn words(numbers: Numbers, own: [Option<[f32; 4]>; LIGHTS]) -> [u32; WORDS] {
    let own = own.into_iter().flat_map(|l| l.unwrap_or_default().map(f32::to_bits));
    let mut words = [0; WORDS];
    words.iter_mut().zip(numbers.into_iter().chain(own)).for_each(|(to, v)| *to = v);
    words
}

/// Records, in `list`: the entries `numbers` of the table at `offset` of `buffer` copied to the place `look` of
/// [`back`]; then those of no strength given what `own` has for them. The table is one shaders write
/// (`gpu`: its address on the card), the list holds it. Whether it left its own compute state on the list.
pub(crate) fn light(list: &HostList, buffer: &ID3D12Resource, offset: u64, gpu: u64, numbers: Numbers, own: [Option<[f32; 4]>; LIGHTS], look: Option<usize>) -> bool {
    let pass = own.iter().any(Option::is_some).then(pass).flatten();
    let look = look.and_then(|at| Some((at, back()?)));
    if pass.is_none() && look.is_none() {
        return false;
    }
    let l = &list.list;
    list.note_gpu_work();
    crate::barriers::everything(list);
    if let Some((at, back)) = look {
        for (n, number) in numbers.into_iter().enumerate() {
            let to = at as u64 * ENTRIES_BYTES + n as u64 * MIXED_BYTES;
            // SAFETY: an open list; both ranges lie in their live buffers (the caller's word for the table).
            unsafe { l.CopyBufferRegion(&back.0, to, buffer, offset + u64::from(number) * MIXED_BYTES, MIXED_BYTES) };
        }
        crate::barriers::everything(list);
    }
    let Some(pass) = pass else { return false };
    // SAFETY: an open list; the table takes unordered access (the caller's word), and nothing before still uses
    // it (the barrier).
    unsafe { pass.record(l, gpu, &words(numbers, own)) };
    crate::barriers::everything(list);
    true
}

impl Pass {
    /// # Safety
    /// An open list; `gpu` names a table shaders may write, 512 entries or as many as the numbers in `words` reach.
    unsafe fn record(&self, l: &ID3D12GraphicsCommandList, gpu: u64, words: &[u32; WORDS]) {
        // SAFETY: the caller's; live objects of ours.
        unsafe {
            l.SetComputeRootSignature(&self.root);
            l.SetComputeRoot32BitConstants(0, WORDS as u32, words.as_ptr().cast(), 0);
            l.SetComputeRootUnorderedAccessView(1, gpu);
            l.SetPipelineState(&self.pipeline);
            l.Dispatch(1, 1, 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(flags: u32, strength: f32, least: f32, most: f32) -> Record {
        let mut bytes = [0u8; RECORD_BYTES as usize];
        for (at, v) in [(32, 1.0f32), (36, 0.5), (40, 0.25), (44, strength), (72, least), (76, most)] {
            bytes[at..at + 4].copy_from_slice(&v.to_le_bytes());
        }
        bytes[64..68].copy_from_slice(&flags.to_le_bytes());
        Record::read(&bytes)
    }

    #[test]
    fn a_light_gets_its_own_strength_within_its_bounds() {
        let strength = |r: Record, range| r.own(range).map(|v| v[3]);
        assert_eq!(record(0x80, 40.0, 0.0, 1000.0).own([0.0; 2]), Some([1.0, 0.5, 0.25, 40.0]));
        assert_eq!(strength(record(0x80, 40.0, 0.0, 10.0), [0.0; 2]), Some(10.0));
        assert_eq!(strength(record(0x81, 40.0, 60.0, 90.0), [0.0; 2]), Some(60.0));
        assert_eq!(strength(record(0x82, 40.0, 0.0, 0.5), [0.0; 2]), Some(20.0));
        assert_eq!(strength(record(0x100, 40.0, 0.0, 0.0), [0.0, 2.0]), Some(80.0));
        assert_eq!(strength(record(0x100, 40.0, 0.0, 0.0), [0.5, 2.0]), Some(20.0));
        assert_eq!(strength(record(0x100, 40.0, 0.0, 0.0), [0.0; 2]), Some(40.0));
        assert_eq!(strength(record(0, 40.0, 50.0, 60.0), [1.0; 2]), Some(40.0));
    }

    #[test]
    fn a_light_that_is_off_or_unsound_is_left() {
        assert_eq!(record(0, 0.0, 0.0, 1000.0).own([1.0; 2]), None);
        assert_eq!(record(0x80, 0.0, 0.0, 1000.0).own([1.0; 2]), None);
        assert_eq!(record(0x80, f32::NAN, 0.0, 1000.0).own([1.0; 2]), None);
        assert_eq!(record(0x100, -1.0, 0.0, 0.0).own([1.0; 2]), None);
    }

    #[test]
    fn the_newest_table_at_an_address_is_the_one_found() {
        let mut all = [Mixed::default(); 16];
        for n in 1..=20u64 {
            keep(&mut all, Mixed { table: n, records: n * 10, ..Default::default() });
        }
        keep(&mut all, Mixed { table: 18, records: 7, ..Default::default() });
        assert_eq!((all[0].table, all[0].records), (18, 7));
        assert_eq!(all.iter().filter(|m| m.table == 18).count(), 1);
        assert_eq!(all.iter().map(|m| m.table).min(), Some(5));
    }

    #[test]
    fn lights_are_seen_to_once_a_frame_and_looked_at_once_a_stay() {
        let mut stay = Stay { last: u64::MAX, frames: 0, seen: Vec::new(), looks: Vec::new() };
        let (one, two) = ((0x1000, [1; LIGHTS]), (0x1000, [2; LIGHTS]));
        for from in [100, 500] {
            for frame in from..from + 40 {
                let look = (frame == from + 9).then_some(0);
                assert_eq!(step(&mut stay, frame, one), Some(look), "{frame}");
                assert_eq!(step(&mut stay, frame, one), None);
                // Another view in the same frame is seen to as well.
                assert_eq!(step(&mut stay, frame, two), Some(look), "{frame}");
            }
        }
    }

    #[test]
    fn the_constants_are_as_the_shader_reads_them() {
        let mut own = [None; LIGHTS];
        own[1] = Some([1.0, 2.0, 3.0, 4.0]);
        let words = words([10, 11, 12, 13, 14, 15, 16, 17], own);
        assert_eq!(words[..8], [10, 11, 12, 13, 14, 15, 16, 17]);
        assert_eq!(words[8..12], [0; 4]);
        assert_eq!(words[12..16], [1.0f32, 2.0, 3.0, 4.0].map(f32::to_bits));
        assert_eq!(words[16..], [0; 24]);
        crate::host::compile(SOURCE, s!("lights"), s!("cs_5_1")).expect("the shader compiles");
    }

    /// On the card: a light of no strength gets its own, and any other entry stays.
    #[test]
    fn only_lights_of_no_strength_are_given_theirs_on_a_card() {
        use windows::Win32::Graphics::{Direct3D::D3D_FEATURE_LEVEL_12_0, Dxgi::Common::*};
        use windows::core::Interface;
        type Table = [[f32; 4]; 64];
        const BYTES: u64 = size_of::<Table>() as u64;
        let mut entries: Table = [[9.0, 9.0, 9.0, 7.0]; 64];
        entries[3] = [0.0; 4];
        entries[5] = [0.5, 0.5, 0.5, 2.0];
        entries[6] = [0.0, 0.0, 0.0, f32::NAN];
        entries[7] = [0.0; 4];
        let words = words([3, 5, 6, 7, 8, 9, 10, 11], std::array::from_fn(|n| (n != 3).then_some([1.0, 2.0, 3.0, 40.0])));
        // SAFETY: plain creations and one submission waited for, on a device of the test's own; every buffer holds
        // a table and lives until then.
        let got = unsafe {
            let mut device: Option<ID3D12Device> = None;
            if D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device).is_err() {
                return;
            }
            let device = device.unwrap();
            let buffer = |kind, state, flags| {
                let mut made: Option<ID3D12Resource> = None;
                let desc = D3D12_RESOURCE_DESC {
                    Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                    Width: BYTES,
                    Height: 1,
                    DepthOrArraySize: 1,
                    MipLevels: 1,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                    Flags: flags,
                    ..Default::default()
                };
                let heap = D3D12_HEAP_PROPERTIES { Type: kind, ..Default::default() };
                device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, state, None, &mut made).unwrap();
                made.unwrap()
            };
            let up = buffer(D3D12_HEAP_TYPE_UPLOAD, D3D12_RESOURCE_STATE_GENERIC_READ, D3D12_RESOURCE_FLAG_NONE);
            let table = buffer(D3D12_HEAP_TYPE_DEFAULT, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
            let back = buffer(D3D12_HEAP_TYPE_READBACK, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_FLAG_NONE);
            let mut at = std::ptr::null_mut();
            up.Map(0, None, Some(&mut at)).unwrap();
            at.cast::<Table>().write_unaligned(entries);
            let kind = D3D12_COMMAND_LIST_TYPE_DIRECT;
            let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: kind, ..Default::default() }).unwrap();
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(kind).unwrap();
            let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, kind, &allocator, None).unwrap();
            let moved = |before, after| {
                list.ResourceBarrier(&[D3D12_RESOURCE_BARRIER {
                    Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
                    Anonymous: D3D12_RESOURCE_BARRIER_0 {
                        Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                            pResource: std::mem::transmute_copy(&table),
                            Subresource: 0,
                            StateBefore: before,
                            StateAfter: after,
                        }),
                    },
                    ..Default::default()
                }])
            };
            list.CopyBufferRegion(&table, 0, &up, 0, BYTES);
            moved(D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
            // (Kept until the card is done: a list holds no pipeline.)
            let pass = make(&device).expect("the pass");
            pass.record(&list, table.GetGPUVirtualAddress(), &words);
            moved(D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_SOURCE);
            list.CopyBufferRegion(&back, 0, &table, 0, BYTES);
            list.Close().unwrap();
            queue.ExecuteCommandLists(&[Some(list.cast().unwrap())]);
            let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
            queue.Signal(&fence, 1).unwrap();
            // (No event: this waits.)
            fence.SetEventOnCompletion(1, Default::default()).unwrap();
            back.Map(0, None, Some(&mut at)).unwrap();
            at.cast::<Table>().read_unaligned()
        };
        let mut want = entries;
        want[3] = [1.0, 2.0, 3.0, 40.0];
        want[6] = want[3];
        assert_eq!(got, want);
    }
}
