//! AURA: the raster proxies of ray tracing, phase 2a: a voxel grid of the title's scene, made on
//! the CPU from the structures it describes ([`crate::rt`]'s `proxy_note`), on a card without
//! inline ray queries (`LARP_SOFT_RT`, tier under 1.1).
//!
//! Each bottom level the title builds or rehydrates is read once (its vertices and indices from
//! title memory, the console's packed indices and quantised positions decoded as the host build
//! decodes them) and kept as its triangles, quantised to 16 bits in its bounds. A compacting copy
//! ([`copied`]) names the same triangles at its destination: the instances name the compacted
//! structures. Each top level (at most every [`TOP_EVERY_MS`]) places the triangles of its
//! instances that meet a grid of [`NX`] x [`NY`] x [`NZ`] cells about the origin of the
//! instances' space, which is the camera's (the title places its instances relative to it). Everything is done by threads of ours
//! below normal priority (one that keeps the bottom levels, [`THREADS`] that place a grid), from copies taken at the title's calls: the title's threads only copy
//! the descriptions (a few hundred bytes a structure, the instance array at most five times a
//! second). Nothing is recorded on the GPU yet and nothing the title sees changes: the grid is
//! counted in the log and, with `LARP_RT_PROXY_DUMP=<folder>`, written there every
//! [`DUMP_EVERY_S`] seconds (at most [`DUMP_MOST`] files), to be checked against the scene.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

/// A cell's edge, in the title's world units (metres).
pub(crate) const CELL: f32 = 0.5;
/// The grid's cells: 64 x 64 m across, 32 m high (the title's world is Z up).
const NX: usize = 128;
const NY: usize = 128;
const NZ: usize = 64;
/// Top levels are placed at most this often.
pub(crate) const TOP_EVERY_MS: u64 = 200;
const DUMP_EVERY_S: u64 = 20;
const DUMP_MOST: u64 = 30;
/// The triangles kept over all bottom levels, at most (18 bytes each).
const MOST_TRIANGLES: u64 = 3 << 20;
/// A bottom level's triangles, at most.
const MOST_IN_ONE: usize = 1 << 20;
/// Triangles in a run with bounds of its own ([`Bottom::runs`]): a large piece (terrain, a
/// building) that only partly meets the grid is placed by its runs that do.
const RUN: usize = 64;
/// Threads that place a top level's instances.
const THREADS: usize = 4;

/// One geometry of a bottom level as the title describes it (title addresses).
pub(crate) struct Geo {
    pub vb: u64,
    pub vformat: u32,
    pub stride: u64,
    pub vertices: u32,
    pub ib: u64,
    pub iformat: u32,
    pub indices: u32,
    pub swap: bool,
    /// The geometry's 3x4 transform (rows), as read at the call.
    pub transform: Option<[f32; 12]>,
}

enum Msg {
    Bottom(u64, Vec<Geo>),
    Copy(u64, u64),
    /// The instances, and the camera's position when the title gave them.
    Top(Vec<[u32; 16]>, Option<[f32; 3]>),
    Freed(u64),
    Released(u64, u64),
}

/// A bottom level's triangles in its own space, each corner quantised to 16 bits a component in
/// its bounds (`lo` + q * `step`); the bounds' centre and radius; the triangles the title gave.
struct Bottom {
    lo: [f32; 3],
    step: [f32; 3],
    tris: Vec<[u16; 9]>,
    triangles: u64,
    centre: [f32; 3],
    radius: f32,
    /// The centre and radius, in its own space, of each [`RUN`] of `tris`.
    runs: Vec<([f32; 3], f32)>,
}

/// The bounds of each [`RUN`] of quantised triangles.
fn runs_of(lo: [f32; 3], step: [f32; 3], tris: &[[u16; 9]]) -> Vec<([f32; 3], f32)> {
    tris.chunks(RUN)
        .map(|run| {
            let mut a = [u16::MAX; 3];
            let mut b = [0u16; 3];
            for t in run {
                for i in 0..9 {
                    a[i % 3] = a[i % 3].min(t[i]);
                    b[i % 3] = b[i % 3].max(t[i]);
                }
            }
            let a: [f32; 3] = std::array::from_fn(|k| lo[k] + f32::from(a[k]) * step[k]);
            let b: [f32; 3] = std::array::from_fn(|k| lo[k] + f32::from(b[k]) * step[k]);
            let centre = std::array::from_fn(|k| (a[k] + b[k]) / 2.0);
            let radius = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt() / 2.0;
            (centre, radius)
        })
        .collect()
}

static TX: OnceLock<Option<SyncSender<Msg>>> = OnceLock::new();
static CAMERA: Mutex<Option<[[f32; 4]; 4]>> = Mutex::new(None);

/// Counts for the log line ([`report`]).
static C: [AtomicU64; 17] = [const { AtomicU64::new(0) }; 17];
const C_BOTTOMS: usize = 0;
const C_TRIANGLES: usize = 1;
const C_TRIS_KEPT: usize = 2;
const C_SKIPPED_FORMAT: usize = 3;
const C_UNREADABLE_VERTICES: usize = 4;
const C_DROPPED: usize = 5;
const C_FILLS: usize = 6;
const C_FILL_US: usize = 7;
const C_OCCUPIED: usize = 8;
const C_PLACED: usize = 9;
const C_NO_CAMERA: usize = 10;
const C_BOTTOM_US: usize = 11;
const C_KNOWN: usize = 12;
const C_UNREADABLE_INDICES: usize = 13;
const C_MISSING: usize = 14;
const C_FULL: usize = 15;
/// Top levels passed over for a newer one that had queued behind them.
const C_TOPS_PASSED: usize = 16;

fn sender() -> Option<&'static SyncSender<Msg>> {
    TX.get_or_init(|| {
        let (tx, rx) = sync_channel::<Msg>(32768);
        match std::thread::Builder::new().name("aura-rt-proxy".into()).spawn(move || worker(rx)) {
            Ok(_) => Some(tx),
            Err(e) => {
                tracing::warn!(error = %e, "ray tracing proxies: the grid's thread could not start");
                None
            }
        }
    })
    .as_ref()
}

fn send(m: Msg) {
    if let Some(tx) = sender() {
        match tx.try_send(m) {
            Ok(()) => {}
            Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => {
                C[C_DROPPED].fetch_add(1, Relaxed);
            }
        }
    }
}

pub(crate) fn bottom(dest: u64, geos: Vec<Geo>) {
    send(Msg::Bottom(dest, geos));
}

pub(crate) fn top(instances: Vec<[u32; 16]>) {
    let eye = (*CAMERA.lock().unwrap_or_else(|e| e.into_inner())).map(|m| [m[3][0], m[3][1], m[3][2]]);
    send(Msg::Top(instances, eye));
}

/// A copy of the structure at `source` to `dest` (a compaction or a clone).
pub(crate) fn copied(dest: u64, source: u64) {
    send(Msg::Copy(dest, source));
}

pub(crate) fn freed(at: u64) {
    send(Msg::Freed(at));
}

pub(crate) fn released(from: u64, to: u64) {
    send(Msg::Released(from, to));
}

/// The title's camera matrix for the frame (rows right, up, back, position), from the thread
/// that records its upscaler dispatch.
pub(crate) fn note_camera(matrix: [[f32; 4]; 4]) {
    *CAMERA.lock().unwrap_or_else(|e| e.into_inner()) = Some(matrix);
    shift_to([matrix[3][0], matrix[3][1], matrix[3][2]]);
}

// AURA phase 2b: the grid for the shaders (`LARP_SOFT_RT_VOXELS`, `larp_shader::emit::SLOT_VOXELS`).
// Each grid placed is written to the next of [`RING`] buffers in the upload heap and published;
// the walks of the shadow programs march the published one. Its header's shift is the camera's
// move since the grid's top level (the instances' space follows the camera), set each frame.

/// Buffers the grids go through: one being written is two grids (at least 400 ms) behind the one
/// the shaders read.
const RING: usize = 3;
const VOXEL_HEADER: usize = larp_shader::emit::VOXEL_HEADER as usize;
const VOXEL_BYTES: usize = VOXEL_HEADER + NX * NY * NZ / 8;
const _: () = assert!(
    NX == larp_shader::emit::VOXELS_X as usize
        && NY == larp_shader::emit::VOXELS_Y as usize
        && NZ == larp_shader::emit::VOXELS_Z as usize
        && CELL == larp_shader::emit::VOXEL_CELL
);

struct Ring {
    /// Each buffer, its mapped bytes and its GPU address.
    bufs: Vec<(windows::Win32::Graphics::Direct3D12::ID3D12Resource, usize, u64)>,
}
// SAFETY: D3D12 resources are free-threaded; the mapped bytes stay valid as long as the buffers,
// which are never released.
unsafe impl Send for Ring {}
// SAFETY: as above.
unsafe impl Sync for Ring {}

static RING_BUFS: OnceLock<Option<Ring>> = OnceLock::new();
static PUBLISHED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// The camera's position (bits) at the top level of each buffer's grid; NaN: not known.
static EYES: [[std::sync::atomic::AtomicU32; 3]; RING] =
    [const { [const { std::sync::atomic::AtomicU32::new(0x7fc0_0000) }; 3] }; RING];

/// Whether the shaders march the grid.
pub(crate) fn voxels_on() -> bool {
    larp_shader::soft_rt_miss() && larp_shader::soft_rt_voxels()
}

fn env_f32(name: &str, default: f32) -> f32 {
    std::env::var(name).ok().and_then(|v| v.trim().parse::<f32>().ok()).filter(|v| v.is_finite() && *v >= 0.0).unwrap_or(default)
}

/// The march's start, step and longest distance (metres): `LARP_SOFT_RT_VOXEL_START`, `_STEP`,
/// `_MOST`. The start passes over the cells of the surface the ray leaves.
fn march() -> [f32; 3] {
    static M: OnceLock<[f32; 3]> = OnceLock::new();
    *M.get_or_init(|| {
        let m = [
            env_f32("LARP_SOFT_RT_VOXEL_START", 0.75),
            env_f32("LARP_SOFT_RT_VOXEL_STEP", 0.25).max(0.05),
            env_f32("LARP_SOFT_RT_VOXEL_MOST", 24.0).min(64.0),
        ];
        tracing::info!(start = m[0], step = m[1], most = m[2], "ray tracing proxies (phase 2b): the shadow programs' walks march the voxel grid (LARP_SOFT_RT_VOXELS)");
        m
    })
}

/// Whether the header follows the camera (`LARP_SOFT_RT_VOXEL_SHIFT=0`: not).
fn shift_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_SOFT_RT_VOXEL_SHIFT").is_ok_and(|v| v.trim() == "0"))
}

fn ring() -> Option<&'static Ring> {
    RING_BUFS
        .get_or_init(|| {
            let host = crate::host::host()?;
            let mut bufs = Vec::with_capacity(RING);
            for _ in 0..RING {
                let Some((buffer, bytes)) = host.upload_buffer(crate::hostmem::Pool::RayTracing, VOXEL_BYTES as u64) else {
                    tracing::warn!("ray tracing proxies: no buffer for the voxel grid; the walks answer as without it");
                    return None;
                };
                // SAFETY: a mapped upload buffer of that many bytes; no grid until one is written.
                unsafe { std::ptr::write_bytes(bytes, 0, VOXEL_BYTES) };
                // SAFETY: a live buffer.
                let gpu = unsafe { buffer.GetGPUVirtualAddress() };
                bufs.push((buffer, bytes as usize, gpu));
            }
            let _ = march();
            Some(Ring { bufs })
        })
        .as_ref()
}

/// The GPU address of the newest grid, for `t<SLOT_VOXELS>` (a header without a grid until there
/// is one); `None` if the buffers could not be made.
pub(crate) fn voxels_address() -> Option<u64> {
    let r = ring()?;
    Some(r.bufs[PUBLISHED.load(std::sync::atomic::Ordering::Acquire)].2)
}

fn header_word(r: &Ring, k: usize, word: usize, value: u32) {
    let at = r.bufs[k].1 as *mut u32;
    // SAFETY: a mapped buffer of `VOXEL_BYTES`; the header's dwords, written whole.
    unsafe { std::ptr::write_volatile(at.add(word), value) };
}

/// The published grid's shift for a camera at `eye`.
fn shift_to(eye: [f32; 3]) {
    let Some(Some(r)) = RING_BUFS.get() else { return };
    let k = PUBLISHED.load(std::sync::atomic::Ordering::Acquire);
    let made: [f32; 3] = std::array::from_fn(|a| f32::from_bits(EYES[k][a].load(Relaxed)));
    let shift: [f32; 3] = if shift_on() && made.iter().chain(eye.iter()).all(|v| v.is_finite()) {
        std::array::from_fn(|a| eye[a] - made[a])
    } else {
        [0.0; 3]
    };
    // A move of more than a grid: none of it holds.
    let far = shift.iter().any(|d| d.abs() > 24.0);
    for a in 0..3 {
        header_word(r, k, a, if far { 0 } else { shift[a].to_bits() });
    }
}

/// Writes `grid`, placed for a camera at `eye`, to the next buffer and publishes it.
fn publish(grid: &[u64], eye: Option<[f32; 3]>) {
    let Some(Some(r)) = RING_BUFS.get() else { return };
    let k = (PUBLISHED.load(std::sync::atomic::Ordering::Relaxed) + 1) % RING;
    let at = r.bufs[k].1 as *mut u8;
    // SAFETY: the grid's bytes fit after the header of a mapped buffer of `VOXEL_BYTES`.
    unsafe { std::ptr::copy_nonoverlapping(grid.as_ptr().cast::<u8>(), at.add(VOXEL_HEADER), NX * NY * NZ / 8) };
    let [start, step, most] = march();
    for (word, value) in [(0, 0), (1, 0), (2, 0), (3, 1), (4, start.to_bits()), (5, step.to_bits()), (6, most.to_bits())] {
        header_word(r, k, word, value);
    }
    let eye = eye.unwrap_or([f32::NAN; 3]);
    for a in 0..3 {
        EYES[k][a].store(eye[a].to_bits(), Relaxed);
    }
    PUBLISHED.store(k, std::sync::atomic::Ordering::Release);
    let now = *CAMERA.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(m) = now {
        shift_to([m[3][0], m[3][1], m[3][2]]);
    }
}

/// The grid's threads run below the title's.
fn lower_priority() {
    #[cfg(windows)]
    // SAFETY: lowers this thread's own priority.
    unsafe {
        use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL};
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    }
}

fn worker(rx: Receiver<Msg>) {
    lower_priority();
    let mut bottoms: HashMap<u64, Arc<Bottom>> = HashMap::new();
    let mut kept: u64 = 0;
    let mut grid = vec![0u64; NX * NY * NZ / 64];
    // Each run in a folder of its own, by its start.
    let run = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let dump = std::env::var_os("LARP_RT_PROXY_DUMP")
        .filter(|d| !d.is_empty())
        .map(|d| std::path::PathBuf::from(d).join(format!("run-{run}")));
    if let Some(d) = &dump {
        let _ = std::fs::create_dir_all(d);
    }
    let mut dumped = 0u64;
    let mut last_dump: Option<Instant> = None;
    while let Ok(m) = rx.recv() {
        let Msg::Top(mut instances, mut eye) = m else {
            keep(m, &mut bottoms, &mut kept);
            continue;
        };
        // A grid takes longer than the title's calls come: what queued meanwhile is taken
        // first, and only the newest top level is placed.
        while let Ok(next) = rx.try_recv() {
            match next {
                Msg::Top(newer, newer_eye) => {
                    instances = newer;
                    eye = newer_eye;
                    C[C_TOPS_PASSED].fetch_add(1, Relaxed);
                }
                other => keep(other, &mut bottoms, &mut kept),
            }
        }
        let camera = *CAMERA.lock().unwrap_or_else(|e| e.into_inner());
        if camera.is_none() {
            C[C_NO_CAMERA].fetch_add(1, Relaxed);
        }
        let began = Instant::now();
        // The instances' space is the camera's: the grid stands about its origin.
        let origin = [-((NX / 2) as i32), -((NY / 2) as i32), -((NZ / 2) as i32)];
        grid.iter_mut().for_each(|w| *w = 0);
        let placed = fill(&mut grid, origin, &instances, &bottoms);
        let occupied: u64 = grid.iter().map(|w| u64::from(w.count_ones())).sum();
        C[C_FILLS].fetch_add(1, Relaxed);
        C[C_FILL_US].fetch_add(began.elapsed().as_micros() as u64, Relaxed);
        C[C_OCCUPIED].store(occupied, Relaxed);
        C[C_PLACED].store(placed, Relaxed);
        if voxels_on() {
            publish(&grid, eye);
        }
        if let Some(dir) = &dump
            && dumped < DUMP_MOST
            && last_dump.is_none_or(|t| t.elapsed().as_secs() >= DUMP_EVERY_S)
        {
            last_dump = Some(Instant::now());
            dumped += 1;
            let camera = camera.unwrap_or([[0.0; 4]; 4]);
            write_dump(dir, dumped, origin, &camera, placed, &instances, &grid);
        }
        C[C_TRIS_KEPT].store(kept, Relaxed);
        C[C_KNOWN].store(bottoms.len() as u64, Relaxed);
    }
}

/// Triangles are counted once however many names share them.
fn forget(b: Arc<Bottom>, kept: &mut u64) {
    if Arc::strong_count(&b) == 1 {
        *kept = kept.saturating_sub(b.tris.len() as u64);
    }
}

/// What a message other than a top level changes in the bottom levels kept.
fn keep(m: Msg, bottoms: &mut HashMap<u64, Arc<Bottom>>, kept: &mut u64) {
    match m {
        Msg::Bottom(dest, geos) => {
            let began = Instant::now();
            let triangles: u64 = geos.iter().map(|g| u64::from(if g.iformat != 0 { g.indices } else { g.vertices }) / 3).sum();
            // A bottom level rebuilt with as many triangles (a character's or a vehicle's,
            // each frame) keeps its shape: in its own space it barely moves.
            if bottoms.get(&dest).is_some_and(|b| b.triangles == triangles) {
                return;
            }
            if *kept >= MOST_TRIANGLES {
                C[C_FULL].fetch_add(1, Relaxed);
                return;
            }
            if let Some(b) = shape(&geos, triangles) {
                *kept += b.tris.len() as u64;
                C[C_BOTTOMS].fetch_add(1, Relaxed);
                C[C_TRIANGLES].fetch_add(b.tris.len() as u64, Relaxed);
                C[C_BOTTOM_US].fetch_add(began.elapsed().as_micros() as u64, Relaxed);
                if let Some(old) = bottoms.insert(dest, Arc::new(b)) {
                    forget(old, kept);
                }
            }
        }
        Msg::Copy(dest, source) => {
            if dest != source
                && let Some(b) = bottoms.get(&source).cloned()
                && let Some(old) = bottoms.insert(dest, b)
            {
                forget(old, kept);
            }
        }
        Msg::Freed(at) => {
            if let Some(old) = bottoms.remove(&at) {
                forget(old, kept);
            }
        }
        Msg::Released(from, to) => {
            let gone: Vec<u64> = bottoms.keys().copied().filter(|&at| at >= from && at < to).collect();
            for at in gone {
                if let Some(old) = bottoms.remove(&at) {
                    forget(old, kept);
                }
            }
        }
        Msg::Top(..) => {}
    }
}

/// Places in `grid` (origin: its first cell) every triangle of the instances that meets it; the
/// instances placed. [`THREADS`] threads take every [`THREADS`]th instance each, in grids of their
/// own that are joined after.
fn fill(grid: &mut [u64], origin: [i32; 3], instances: &[[u32; 16]], bottoms: &HashMap<u64, Arc<Bottom>>) -> u64 {
    let parts: Vec<(Vec<u64>, u64, u64)> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..THREADS)
            .map(|t| {
                scope.spawn(move || {
                    lower_priority();
                    let mut own = vec![0u64; NX * NY * NZ / 64];
                    let (placed, missing) = fill_some(&mut own, origin, instances.iter().skip(t).step_by(THREADS), bottoms);
                    (own, placed, missing)
                })
            })
            .collect();
        threads.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    let (mut placed, mut missing) = (0, 0);
    for (own, p, m) in parts {
        for (w, o) in grid.iter_mut().zip(own) {
            *w |= o;
        }
        placed += p;
        missing += m;
    }
    C[C_MISSING].store(missing, Relaxed);
    placed
}

/// [`fill`] for some of the instances: those placed and those whose bottom level is not known.
fn fill_some<'a>(
    grid: &mut [u64],
    origin: [i32; 3],
    instances: impl Iterator<Item = &'a [u32; 16]>,
    bottoms: &HashMap<u64, Arc<Bottom>>,
) -> (u64, u64) {
    let lo = origin.map(|o| o as f32 * CELL);
    let hi = [lo[0] + NX as f32 * CELL, lo[1] + NY as f32 * CELL, lo[2] + NZ as f32 * CELL];
    let outside = |c: [f32; 3], r: f32| !c.iter().all(|v| v.is_finite()) || (0..3).any(|k| c[k] + r < lo[k] || c[k] - r > hi[k]);
    let mut placed = 0;
    let mut missing = 0;
    let mut cells: Vec<[i32; 3]> = Vec::with_capacity(4096);
    for d in instances {
        // InstanceID (24) | InstanceMask (8) at +48.
        if d[12] >> 24 == 0 {
            continue;
        }
        let blas = u64::from(d[14]) | u64::from(d[15]) << 32;
        if blas == 0 {
            continue;
        }
        let Some(b) = bottoms.get(&blas) else {
            missing += 1;
            continue;
        };
        let m: [f32; 12] = std::array::from_fn(|i| f32::from_bits(d[i]));
        let at = |p: [f32; 3]| -> [f32; 3] {
            [
                m[0] * p[0] + m[1] * p[1] + m[2] * p[2] + m[3],
                m[4] * p[0] + m[5] * p[1] + m[6] * p[2] + m[7],
                m[8] * p[0] + m[9] * p[1] + m[10] * p[2] + m[11],
            ]
        };
        let scale = (0..3)
            .map(|r| (m[r * 4] * m[r * 4] + m[r * 4 + 1] * m[r * 4 + 1] + m[r * 4 + 2] * m[r * 4 + 2]).sqrt())
            .fold(0f32, f32::max);
        if outside(at(b.centre), b.radius * scale + CELL) {
            continue;
        }
        placed += 1;
        for (run, &(centre, radius)) in b.tris.chunks(RUN).zip(&b.runs) {
            if outside(at(centre), radius * scale + CELL) {
                continue;
            }
            for t in run {
                let corner = |i: usize| -> [f32; 3] { at(std::array::from_fn(|k| b.lo[k] + f32::from(t[3 * i + k]) * b.step[k])) };
                let (p, q, s) = (corner(0), corner(1), corner(2));
                if (0..3).any(|k| p[k].max(q[k]).max(s[k]) < lo[k] || p[k].min(q[k]).min(s[k]) > hi[k]) {
                    continue;
                }
                cells.clear();
                sample(p, q, s, &mut cells);
                for cell in &cells {
                    let x = i64::from(cell[0]) - i64::from(origin[0]);
                    let y = i64::from(cell[1]) - i64::from(origin[1]);
                    let z = i64::from(cell[2]) - i64::from(origin[2]);
                    if (0..NX as i64).contains(&x) && (0..NY as i64).contains(&y) && (0..NZ as i64).contains(&z) {
                        let i = (z as usize * NY + y as usize) * NX + x as usize;
                        grid[i / 64] |= 1 << (i % 64);
                    }
                }
            }
        }
    }
    (placed, missing)
}

/// A bottom level's triangles, quantised in its bounds; `None` if none could be read.
fn shape(geos: &[Geo], triangles: u64) -> Option<Bottom> {
    let mut all: Vec<[[f32; 3]; 3]> = Vec::with_capacity((triangles as usize).min(MOST_IN_ONE));
    for g in geos {
        let Some(vertices) = positions(g) else { continue };
        let Some(tris) = corners(g, vertices.len()) else { continue };
        for t in tris {
            if all.len() >= MOST_IN_ONE {
                break;
            }
            let c = t.map(|i| vertices[i as usize]);
            if c.iter().flatten().all(|v| v.is_finite() && v.abs() < 1e6) {
                all.push(c);
            }
        }
    }
    if all.is_empty() {
        return None;
    }
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for c in all.iter().flatten() {
        for k in 0..3 {
            lo[k] = lo[k].min(c[k]);
            hi[k] = hi[k].max(c[k]);
        }
    }
    let step: [f32; 3] = std::array::from_fn(|k| ((hi[k] - lo[k]) / 65535.0).max(1e-6));
    let q = |v: f32, k: usize| -> u16 { ((v - lo[k]) / step[k]).round().clamp(0.0, 65535.0) as u16 };
    let tris: Vec<[u16; 9]> = all.iter().map(|c| std::array::from_fn(|i| q(c[i / 3][i % 3], i % 3))).collect();
    let centre = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0];
    let radius = ((hi[0] - lo[0]).powi(2) + (hi[1] - lo[1]).powi(2) + (hi[2] - lo[2]).powi(2)).sqrt() / 2.0;
    let runs = runs_of(lo, step, &tris);
    Some(Bottom { lo, step, tris, triangles, centre, radius, runs })
}

/// The cells a triangle touches: points over it no further apart than 0.7 of a cell (at most
/// 48 steps a side).
fn sample(a: [f32; 3], b: [f32; 3], c: [f32; 3], out: &mut Vec<[i32; 3]>) {
    if !a.iter().chain(&b).chain(&c).all(|v| v.is_finite() && v.abs() < 1e6) {
        return;
    }
    let len = |p: [f32; 3], q: [f32; 3]| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt();
    let e = len(a, b).max(len(b, c)).max(len(c, a));
    let n = ((e / (CELL * 0.7)).ceil() as u32).clamp(1, 48);
    let nf = n as f32;
    for i in 0..=n {
        for j in 0..=(n - i) {
            let (u, v) = (i as f32 / nf, j as f32 / nf);
            let p: [f32; 3] = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * u + (c[k] - a[k]) * v);
            out.push(p.map(|x| (x / CELL).floor() as i32));
        }
    }
}

fn read_bytes(at: u64, len: u64, reader: crate::pieces::Reader) -> Option<Vec<u8>> {
    if at == 0 || len == 0 || len > 64 << 20 {
        return None;
    }
    let at = crate::pieces::readable(at, len, reader);
    let mut bytes = vec![0u8; len as usize];
    if crate::host::read_title(at as *const u8, &mut bytes) { Some(bytes) } else { None }
}

fn dword(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn half(h: u16) -> f32 {
    let s = u32::from(h >> 15) << 31;
    let e = u32::from((h >> 10) & 0x1F);
    let m = u32::from(h & 0x3FF);
    let bits = match e {
        0 if m == 0 => s,
        0 => {
            // subnormal
            let mut e = 127 - 15 + 1;
            let mut m = m;
            while m & 0x400 == 0 {
                m <<= 1;
                e -= 1;
            }
            s | (e << 23) | ((m & 0x3FF) << 13)
        }
        31 => s | 0x7F80_0000 | (m << 13),
        _ => s | ((e + 127 - 15) << 23) | (m << 13),
    };
    f32::from_bits(bits)
}

/// A geometry's vertex positions in its bottom level's space (its transform applied).
fn positions(g: &Geo) -> Option<Vec<[f32; 3]>> {
    if g.vertices == 0 || g.vertices > 1 << 20 {
        return None;
    }
    let n = u64::from(g.vertices);
    let mut out = Vec::with_capacity(n as usize);
    match g.vformat {
        6 | 10 | 13 => {
            let size = if g.vformat == 6 { 12 } else { 8 };
            let Some(b) = read_bytes(g.vb, (n - 1) * g.stride + size, crate::pieces::Reader::Header) else {
                C[C_UNREADABLE_VERTICES].fetch_add(1, Relaxed);
                return None;
            };
            for v in 0..n as usize {
                let at = v * g.stride as usize;
                let p = match g.vformat {
                    6 => [0, 4, 8].map(|o| f32::from_bits(dword(&b, at + o))),
                    10 => [0, 2, 4].map(|o| half(u16::from_le_bytes([b[at + o], b[at + o + 1]]))),
                    _ => [0, 2, 4].map(|o| (f32::from(i16::from_le_bytes([b[at + o], b[at + o + 1]])) / 32767.0).max(-1.0)),
                };
                out.push(p);
            }
        }
        16 => {
            const HEADER: u64 = 32;
            let Some(b) = read_bytes(g.vb.checked_sub(HEADER)?, HEADER + (n - 1) * g.stride + 8, crate::pieces::Reader::Header) else {
                C[C_UNREADABLE_VERTICES].fetch_add(1, Relaxed);
                return None;
            };
            let head: [u32; 8] = std::array::from_fn(|i| dword(&b, 4 * i));
            for v in 0..n as usize {
                let at = HEADER as usize + v * g.stride as usize;
                let (d0, d1) = (dword(&b, at), dword(&b, at + 4));
                let q = [d0 >> 8, ((d1 & 0xFFFF) << 8) | (d0 & 0xFF), d1 >> 16];
                let p: [f32; 3] = std::array::from_fn(|i| q[i] as f32 * f32::from_bits(head[4 + i]) + f32::from_bits(head[i]));
                out.push(match head[3] {
                    0 => [p[2], p[1], p[0]],
                    1 => [p[1], p[2], p[0]],
                    _ => p,
                });
            }
        }
        _ => {
            C[C_SKIPPED_FORMAT].fetch_add(1, Relaxed);
            return None;
        }
    }
    if let Some(m) = g.transform {
        for p in &mut out {
            let q = *p;
            *p = [
                m[0] * q[0] + m[1] * q[1] + m[2] * q[2] + m[3],
                m[4] * q[0] + m[5] * q[1] + m[6] * q[2] + m[7],
                m[8] * q[0] + m[9] * q[1] + m[10] * q[2] + m[11],
            ];
        }
    }
    Some(out)
}

/// A geometry's triangles as vertex indices (each below `vertices`).
fn corners(g: &Geo, vertices: usize) -> Option<Vec<[u32; 3]>> {
    let ok = |t: [u32; 3]| t.iter().all(|&i| (i as usize) < vertices);
    let mut out = Vec::new();
    match g.iformat {
        0 => {
            for t in 0..vertices / 3 {
                let t = t as u32 * 3;
                out.push([t, t + 1, t + 2]);
            }
        }
        57 | 42 => {
            let size = if g.iformat == 57 { 2 } else { 4 };
            let n = u64::from(g.indices / 3 * 3);
            let Some(b) = read_bytes(g.ib, n * size, crate::pieces::Reader::PackedIndices) else {
                C[C_UNREADABLE_INDICES].fetch_add(1, Relaxed);
                return None;
            };
            let at = |i: usize| -> u32 {
                if size == 2 { u32::from(u16::from_le_bytes([b[2 * i], b[2 * i + 1]])) } else { dword(&b, 4 * i) }
            };
            for t in 0..(n / 3) as usize {
                let tri = [at(3 * t), at(3 * t + 1), at(3 * t + 2)];
                if ok(tri) {
                    out.push(tri);
                }
            }
        }
        53 => {
            // The console's packed indices (`crate::rt`'s DECODE, on the CPU).
            let len = crate::bvh::packed_indices(g.ib);
            let Some(b) = read_bytes(g.ib, len, crate::pieces::Reader::PackedIndices) else {
                C[C_UNREADABLE_INDICES].fetch_add(1, Relaxed);
                return None;
            };
            let bytes = b.len();
            if bytes < 12 {
                return None;
            }
            let blocks = (dword(&b, 0) & 0x1FFFF) as usize;
            let words = dword(&b, 4) as usize;
            let first = 12 + 16 * blocks;
            if first > bytes || words > (bytes - first) / 4 {
                return None;
            }
            let at = first + 4 * words;
            let u16at = |o: usize| -> Option<u32> {
                (o + 1 < bytes).then(|| u32::from(u16::from_le_bytes([b[o], b[o + 1]])))
            };
            let triangles = (g.indices / 3) as usize;
            for t in 0..triangles.min(words) {
                let tri = dword(&b, first + 4 * t);
                let id = (tri >> 21) as usize;
                if id >= blocks {
                    continue;
                }
                let (rx, ry) = (dword(&b, 12 + 16 * id), dword(&b, 12 + 16 * id + 4));
                let base = (((rx >> 14) & 1) << 16 | (ry & 0xFFFF)) as usize;
                let mut c = [tri & 0x7F, (tri >> 7) & 0x7F, (tri >> 14) & 0x7F];
                if g.swap {
                    c.swap(0, 2);
                }
                let v = c.map(|k| u16at(at + 2 * (base + k as usize)));
                if let [Some(a), Some(bb), Some(cc)] = v
                    && ok([a, bb, cc])
                {
                    out.push([a, bb, cc]);
                }
            }
        }
        _ => {
            C[C_SKIPPED_FORMAT].fetch_add(1, Relaxed);
            return None;
        }
    }
    Some(out)
}

fn write_dump(dir: &std::path::Path, n: u64, origin: [i32; 3], camera: &[[f32; 4]; 4], placed: u64, instances: &[[u32; 16]], grid: &[u64]) {
    let mut bytes = Vec::with_capacity(grid.len() * 8 + 256);
    bytes.extend_from_slice(b"AURAVOX1");
    for v in [NX as u32, NY as u32, NZ as u32] {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    bytes.extend_from_slice(&CELL.to_le_bytes());
    for v in origin {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    for row in camera {
        for v in row {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
    }
    bytes.extend_from_slice(&(placed as u32).to_le_bytes());
    bytes.extend_from_slice(&(instances.len() as u32).to_le_bytes());
    for w in grid {
        bytes.extend_from_slice(&w.to_le_bytes());
    }
    // The instances' positions (the transform's last column), to check the grid's space.
    for d in instances {
        for i in [3, 7, 11] {
            bytes.extend_from_slice(&d[i].to_le_bytes());
        }
    }
    let path = dir.join(format!("grid-{n:02}.bin"));
    if let Err(e) = std::fs::write(&path, &bytes) {
        tracing::warn!(error = %e, "ray tracing proxies: the grid could not be written");
    }
}

/// The grid's counts since the last line, with the frame line.
pub(crate) fn report() {
    if TX.get().is_none() {
        return;
    }
    let take = |i: usize| C[i].swap(0, Relaxed);
    let now = |i: usize| C[i].load(Relaxed);
    let fills = take(C_FILLS);
    let bottoms = take(C_BOTTOMS);
    let camera = *CAMERA.lock().unwrap_or_else(|e| e.into_inner());
    tracing::info!(
        bottoms_made = bottoms,
        their_triangles = take(C_TRIANGLES),
        ms_a_bottom = format_args!("{:.2}", take(C_BOTTOM_US) as f64 / 1e3 / bottoms.max(1) as f64),
        names_known = now(C_KNOWN),
        triangles_kept = now(C_TRIS_KEPT),
        kept_mb = format_args!("{:.1}", now(C_TRIS_KEPT) as f64 * 18.0 / 1048576.0),
        grids = fills,
        ms_a_grid = format_args!("{:.2}", take(C_FILL_US) as f64 / 1e3 / fills.max(1) as f64),
        cells_filled = now(C_OCCUPIED),
        of_cells = NX * NY * NZ,
        instances_placed = now(C_PLACED),
        instances_without_cells = now(C_MISSING),
        formats_skipped = take(C_SKIPPED_FORMAT),
        unreadable_vertices = take(C_UNREADABLE_VERTICES),
        unreadable_indices = take(C_UNREADABLE_INDICES),
        dropped = take(C_DROPPED),
        grids_passed = take(C_TOPS_PASSED),
        full = take(C_FULL),
        no_camera = take(C_NO_CAMERA),
        eye = ?camera.map(|m| [m[3][0], m[3][1], m[3][2]]),
        "ray tracing proxies (phase 2a): the voxel grid about the instances' origin (the camera)"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_floats_read_as_the_card_reads_them() {
        assert_eq!(half(0x3C00), 1.0);
        assert_eq!(half(0xC000), -2.0);
        assert_eq!(half(0x0000), 0.0);
        assert_eq!(half(0x7BFF), 65504.0);
        assert!((half(0x0001) - 5.960_464_5e-8).abs() < 1e-12);
    }

    #[test]
    fn a_triangle_touches_every_cell_under_it() {
        // A 4 m x 4 m right triangle on z = 0.1: every cell of its half of the square is touched.
        let mut out = Vec::new();
        sample([0.0, 0.0, 0.1], [4.0, 0.0, 0.1], [0.0, 4.0, 0.1], &mut out);
        out.sort_unstable();
        out.dedup();
        for x in 0..8 {
            for y in 0..8 - x {
                if x + y < 7 {
                    assert!(out.contains(&[x, y, 0]), "cell {x},{y} missed");
                }
            }
        }
        assert!(out.iter().all(|c| c[2] == 0 && c[0] + c[1] <= 8));
    }

    #[test]
    fn an_instance_of_a_compacted_floor_fills_its_cells() {
        // A 10 m x 10 m floor 1 m under the origin, kept as one bottom level and named again at
        // its compacted copy, which the instance names.
        let c = [[-5.0f32, -5.0, -1.2], [5.0, -5.0, -1.2], [-5.0, 5.0, -1.2]];
        let lo = [-5.0f32, -5.0, -1.2];
        let step: [f32; 3] = std::array::from_fn(|k| ((5.0f32.max(c[2][k]) - lo[k]) / 65535.0).max(1e-6));
        let q = |v: f32, k: usize| ((v - lo[k]) / step[k]).round().clamp(0.0, 65535.0) as u16;
        let tris = vec![std::array::from_fn(|i| q(c[i / 3][i % 3], i % 3))];
        let runs = runs_of(lo, step, &tris);
        let b = Arc::new(Bottom { lo, step, tris, triangles: 1, centre: [0.0, 0.0, -1.2], radius: 7.1, runs });
        let mut bottoms = HashMap::new();
        bottoms.insert(0x2000u64, b);
        let mut d = [0u32; 16];
        for (i, v) in [1.0f32, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0].iter().enumerate() {
            d[i] = v.to_bits();
        }
        d[12] = 0xFF << 24;
        d[14] = 0x2000;
        let mut grid = vec![0u64; NX * NY * NZ / 64];
        let origin = [-((NX / 2) as i32), -((NY / 2) as i32), -((NZ / 2) as i32)];
        assert_eq!(fill(&mut grid, origin, &[d], &bottoms), 1);
        let on = |x: i32, y: i32, z: i32| {
            let (x, y, z) = ((x - origin[0]) as usize, (y - origin[1]) as usize, (z - origin[2]) as usize);
            let i = (z * NY + y) * NX + x;
            grid[i / 64] >> (i % 64) & 1 == 1
        };
        // z = -1.2 m is cell -3; (-4, -4) is under the triangle, (8, 8) is not.
        assert!(on(-4, -4, -3));
        assert!(!on(8, 8, -3));
        assert!(!on(-4, -4, 0));
    }

    #[test]
    fn far_or_broken_triangles_are_left_out() {
        let mut out = Vec::new();
        sample([f32::NAN, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], &mut out);
        sample([2e6, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], &mut out);
        assert!(out.is_empty());
    }
}
