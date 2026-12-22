//! AURA: the raster proxies of ray tracing, phase 2a: a voxel grid of the title's scene, made on
//! the CPU from the structures it describes ([`crate::rt`]'s `proxy_note`), on a card without
//! inline ray queries (`LARP_SOFT_RT`, tier under 1.1).
//!
//! Each bottom level the title builds or rehydrates is read once (its vertices and indices from
//! title memory, the console's packed indices and quantised positions decoded as the host build
//! decodes them) and kept as its triangles, quantised to 16 bits in its bounds. A compacting copy
//! ([`copied`]) names the same triangles at its destination: the instances name the compacted
//! structures. Each top level (at most every [`top_every_ms`]) places the triangles of its
//! instances that meet a grid of [`NX`] x [`NY`] x [`NZ`] cells about the origin of the
//! instances' space, which is the camera's (the title places its instances relative to it). Everything is done by threads of ours
//! below normal priority (one that keeps the bottom levels, [`threads`] that place a grid), from copies taken at the title's calls: the title's threads only copy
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
/// How often at most top levels are placed (ms), and by how many threads: less on a processor of
/// up to 12 threads, where the title needs them. The header's shift follows the camera between grids.
const PACE: (u64, usize) = (200, 2);
const PACE_SMALL: (u64, usize) = (500, 1);

fn pace_of(processors: usize) -> (u64, usize) {
    if processors > 12 { PACE } else { PACE_SMALL }
}

fn pace() -> (u64, usize) {
    static P: OnceLock<(u64, usize)> = OnceLock::new();
    *P.get_or_init(|| pace_of(std::thread::available_parallelism().map_or(1, |n| n.get())))
}

/// The pace, or four times what the last grid took: in a crowded street one took 150 ms and up to
/// 600, and the grids alone kept the better part of two cores from the title.
pub(crate) fn top_every_ms() -> u64 {
    spaced(pace().0, LAST_GRID_MS.load(Relaxed))
}

static LAST_GRID_MS: AtomicU64 = AtomicU64::new(0);

fn spaced(least: u64, took: u64) -> u64 {
    least.max((4 * took).min(1500))
}

/// Threads that place a top level's instances.
fn threads() -> usize {
    pace().1
}

const DUMP_EVERY_S: u64 = 20;
const DUMP_MOST: u64 = 30;
/// The triangles kept over all bottom levels, at most (18 bytes each).
const MOST_TRIANGLES: u64 = 3 << 20;
/// A bottom level's triangles, at most.
const MOST_IN_ONE: usize = 1 << 20;
/// Triangles in a run with bounds of its own ([`Bottom::runs`]): a large piece (terrain, a
/// building) that only partly meets the grid is placed by its runs that do.
const RUN: usize = 64;
/// Instances placed on the one thread, without [`threads`].
const FEW: usize = 48;
/// The grid of what stands still is made anew when the camera is this far (metres) from where it
/// was made across (the marches reach 24 m, the grid 32) and up (it reaches 16), ...
const STILL_MOST: [f32; 3] = [12.0, 12.0, 4.0];
/// ... when something in it moved or went, at most this often, ...
const STILL_GONE_MS: u128 = 1000;
/// ... and at least this often.
const STILL_OLD_MS: u128 = 10_000;
/// An instance this near (metres, each axis) its place of the last top level stands still.
const SAME_PLACE: f32 = 0.03;
/// One that stands still may be this far from where the still grid has it.
const SAME_HOME: f32 = 0.1;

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
    /// The title calls it opaque: no glass, no leaves, no mesh fence.
    pub opaque: bool,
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
    /// The opaque ones first, `opaque` of them.
    tris: Vec<[u16; 9]>,
    opaque: usize,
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
static C: [AtomicU64; 23] = [const { AtomicU64::new(0) }; 23];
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
/// Grids of what stands still made anew; instances placed in them since; instances that move.
const C_STILLS: usize = 17;
const C_ADDED: usize = 18;
const C_MOVING: usize = 19;
/// Instances found where the last top level had them, of those looked for.
const C_FOUND: usize = 20;
const C_LOOKED: usize = 21;
/// Cells the newest grid leaves out for the sun ([`panes_open`]).
const C_PANES: usize = 22;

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

/// The camera [`note_camera`] had last.
pub(crate) fn camera() -> Option<[[f32; 4]; 4]> {
    *CAMERA.lock().unwrap_or_else(|e| e.into_inner())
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
    // A move of more than a grid: none of it holds, and the walks answer as without one.
    let far = shift.iter().any(|d| d.abs() > 24.0);
    header_word(r, k, 3, u32::from(!far));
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

/// How much of the sky the camera sees over it in the newest grid (bits; NaN: no grid yet).
static SKY_OPEN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x7fc0_0000);

/// 0 in a room, 1 in a street: from the part of the directions upwards that leave the grid free.
/// A roof lets a few through, and a street has walls.
/// Settled in time ([`settle`]), so a sign passed under, or a camera that crouches or looks down at a
/// doorway, does not switch the place's light.
pub(crate) fn outdoors() -> Option<f32> {
    static SETTLED: std::sync::Mutex<Option<(f32, Instant)>> = std::sync::Mutex::new(None);
    let open = f32::from_bits(SKY_OPEN.load(Relaxed));
    if !open.is_finite() {
        return None;
    }
    let now = Instant::now();
    let mut settled = SETTLED.lock().unwrap_or_else(|e| e.into_inner());
    let open = settled.map_or(open, |(was, t)| settle(was, open, now.duration_since(t).as_secs_f32()));
    *settled = Some((open, now));
    Some(((open - 0.15) / 0.35).clamp(0.0, 1.0))
}

/// `was` after `dt` seconds towards `open`, two thirds of the way in 1.2 s, and in 0.8 under a
/// roof: the street's light stayed on in garages and shops, which began washed out.
fn settle(was: f32, open: f32, dt: f32) -> f32 {
    open + (was - open) * (-dt / if open < was { 0.8 } else { 1.2 }).exp()
}

/// The part of 32 directions 30 degrees or more above the horizon that leave `grid` free from `at`.
fn open_above(grid: &[u64], origin: [i32; 3], at: [f32; 3]) -> f32 {
    open_within(grid, origin, at, 0.5, 1.0)
}

/// The same between 5 and 25 degrees up: the open sides of a bridge or a lane under a building.
/// Under the middle of a wide bridge none above is open, and the shade went dark there between
/// two lit ends; a garage's walls shut these too.
fn open_aside(grid: &[u64], origin: [i32; 3], at: [f32; 3]) -> f32 {
    open_within(grid, origin, at, 0.087, 0.423)
}

/// How open the place is: the sky above, or less of it for open sides.
fn sky_open(grid: &[u64], origin: [i32; 3], at: [f32; 3]) -> f32 {
    open_above(grid, origin, at).max(0.7 * open_aside(grid, origin, at))
}

/// The part of 32 directions whose sine of height is from `low` to `high` that leave `grid` free.
fn open_within(grid: &[u64], origin: [i32; 3], at: [f32; 3], low: f32, high: f32) -> f32 {
    let free = (0..32).filter(|&i| {
        let up = low + (high - low) * (i as f32 + 0.5) / 32.0;
        let (sin, cos) = (i as f32 * 2.399_963).sin_cos();
        let across = (1.0 - up * up).sqrt();
        (3..400).map(|n| n as f32 * 0.25).find_map(|t| {
            let p = [at[0] + cos * across * t, at[1] + sin * across * t, at[2] + up * t];
            let q: [i32; 3] = std::array::from_fn(|k| (p[k] / CELL).floor() as i32 - origin[k]);
            if !(0..NX as i32).contains(&q[0]) || !(0..NY as i32).contains(&q[1]) || !(0..NZ as i32).contains(&q[2]) {
                return Some(true);
            }
            let i = (q[2] as usize * NY + q[1] as usize) * NX + q[0] as usize;
            (grid[i / 64] >> (i % 64) & 1 == 1).then_some(false)
        }) == Some(true)
    });
    free.count() as f32 / 32.0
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
    let mut grid = vec![0u64; 2 * WORDS];
    let mut layers = Layers::new();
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
        let mut at = [0.0; 3];
        let placed = if let Some(now) = eye.filter(|_| layers_on()) {
            let (placed, made) = layers.top(&mut grid, origin, &instances, now, &bottoms);
            at = std::array::from_fn(|k| now[k] - made[k]);
            eye = Some(made);
            placed
        } else {
            grid.fill(0);
            fill(&mut grid, origin, &instances, &bottoms)
        };
        let (all, solid) = grid.split_at(WORDS);
        SKY_OPEN.store(sky_open(all, origin, at).to_bits(), Relaxed);
        let see_through = panes_open() && outdoors().is_some_and(|o| o < 0.25) && roof_kept(all, solid, origin, at);
        C[C_PANES].store(if see_through { filled(all) - filled(solid) } else { 0 }, Relaxed);
        let occupied: u64 = all.iter().map(|w| u64::from(w.count_ones())).sum();
        C[C_FILLS].fetch_add(1, Relaxed);
        let took = began.elapsed();
        C[C_FILL_US].fetch_add(took.as_micros() as u64, Relaxed);
        LAST_GRID_MS.store(took.as_millis() as u64, Relaxed);
        C[C_OCCUPIED].store(occupied, Relaxed);
        C[C_PLACED].store(placed, Relaxed);
        if voxels_on() {
            publish(if see_through { solid } else { all }, eye);
        }
        if let Some(dir) = &dump
            && dumped < DUMP_MOST
            && last_dump.is_none_or(|t| t.elapsed().as_secs() >= DUMP_EVERY_S)
        {
            last_dump = Some(Instant::now());
            dumped += 1;
            let camera = camera.unwrap_or([[0.0; 4]; 4]);
            write_dump(dir, dumped, origin, &camera, placed, &instances, all);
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

/// Whether what stands still is kept from one grid to the next (`LARP_SOFT_RT_VOXEL_LAYERS=0`:
/// every grid is placed whole).
fn layers_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_SOFT_RT_VOXEL_LAYERS").is_ok_and(|v| v.trim() == "0"))
}

/// The bottom level an instance names. Its id is left out: the title numbers its instances anew
/// as their order changes.
fn name_of(d: &[u32; 16]) -> [u32; 2] {
    [d[14], d[15]]
}

/// An instance's turn and scale.
fn turn_of(d: &[u32; 16]) -> [f32; 9] {
    [0, 1, 2, 4, 5, 6, 8, 9, 10].map(|i| f32::from_bits(d[i]))
}

fn place_of(d: &[u32; 16]) -> [f32; 3] {
    [3, 7, 11].map(|i| f32::from_bits(d[i]))
}

fn near(a: [f32; 3], b: [f32; 3], most: f32) -> bool {
    (0..3).all(|k| (a[k] - b[k]).abs() <= most)
}

impl Seen {
    /// Whether `d` may be the same instance: turned alike, shown alike.
    fn alike(&self, d: &[u32; 16]) -> bool {
        self.mask == d[12] >> 24 && self.turn.iter().zip(turn_of(d)).all(|(a, b)| (a - b).abs() <= 1e-3)
    }
}

/// An instance of the last top level.
struct Seen {
    at: [f32; 3],
    turn: [f32; 9],
    mask: u32,
    /// Where the still grid has it (in that grid's space) and whether it has cells there.
    kept: Option<([f32; 3], bool)>,
    found: bool,
}

/// The grid in two layers. What stands still (streets, buildings) is placed once in a grid that
/// stays where it was made, and only what comes to stand still is added to it; what moves is
/// placed over a copy of it at each top level. The instances' space follows the camera: an
/// instance stands still if it moved from the last top level as most of the others did.
struct Layers {
    still: Vec<u64>,
    /// When `still` was made.
    made: Option<Instant>,
    /// The instances' space of the last top level from that of `still`.
    offset: [f32; 3],
    last: HashMap<[u32; 2], Vec<Seen>>,
    last_eye: [f32; 3],
    /// Instances with cells in `still` that moved or went since.
    gone: u64,
    /// Scratch storage reused between top levels.
    moves: Vec<[f32; 3]>,
    votes: HashMap<[i32; 3], u32>,
    stands: Vec<(bool, Option<([f32; 3], bool)>)>,
    add: Vec<usize>,
    moving: Vec<usize>,
}

impl Layers {
    fn new() -> Self {
        Layers {
            still: vec![0u64; 2 * WORDS], made: None, offset: [0.0; 3], last: HashMap::new(), last_eye: [0.0; 3], gone: 0,
            moves: Vec::new(), votes: HashMap::new(), stands: Vec::new(), add: Vec::new(), moving: Vec::new(),
        }
    }

    /// How far the instances' space moved since the last top level: the move most of the
    /// instances agree on, near what the camera says; the camera's if few agree.
    fn moved(&mut self, instances: &[[u32; 16]], eye: [f32; 3]) -> [f32; 3] {
        const BIN: f32 = 0.02;
        let by_eye: [f32; 3] = std::array::from_fn(|k| eye[k] - self.last_eye[k]);
        let moves = &mut self.moves;
        let votes = &mut self.votes;
        moves.clear();
        moves.reserve(instances.len());
        votes.clear();
        for d in instances {
            // Of what is named often (a fence's pieces) the pairs say little.
            let Some(seen) = self.last.get(&name_of(d)).filter(|s| s.len() <= 8) else { continue };
            let at = place_of(d);
            for s in seen.iter().filter(|s| s.alike(d)) {
                let m: [f32; 3] = std::array::from_fn(|k| s.at[k] - at[k]);
                if near(m, by_eye, 4.0) {
                    moves.push(m);
                    *votes.entry(m.map(|v| (v / BIN).round() as i32)).or_default() += 1;
                }
            }
        }
        let Some((&most, _)) = votes.iter().max_by_key(|v| (*v.1, *v.0)) else { return by_eye };
        let most = most.map(|v| v as f32 * BIN);
        let (mut sum, mut n) = ([0.0f64; 3], 0u32);
        for m in moves.iter().filter(|m| near(**m, most, BIN)) {
            (0..3).for_each(|k| sum[k] += f64::from(m[k]));
            n += 1;
        }
        if n < 16 { by_eye } else { sum.map(|v| (v / f64::from(n)) as f32) }
    }

    /// Writes to `grid` the instances of a top level whose camera is at `eye`; the instances with
    /// cells in it and where the camera would be if the instances' space were still the grid's
    /// (the instances' origin is not always the camera).
    fn top(&mut self, grid: &mut [u64], origin: [i32; 3], instances: &[[u32; 16]], eye: [f32; 3], bottoms: &HashMap<u64, Arc<Bottom>>) -> (u64, [f32; 3]) {
        let moved = self.moved(instances, eye);
        self.last_eye = eye;
        for k in 0..3 {
            self.offset[k] += moved[k];
        }
        let offset = self.offset;
        // Each instance: whether it stands still, and what the still grid has of it.
        let stands = &mut self.stands;
        stands.clear();
        stands.reserve(instances.len());
        for d in instances {
            let at = place_of(d);
            let was: [f32; 3] = std::array::from_fn(|k| at[k] + moved[k]);
            let seen = self.last.get_mut(&name_of(d)).and_then(|s| s.iter_mut().find(|s| !s.found && near(s.at, was, SAME_PLACE) && s.alike(d)));
            stands.push(match seen {
                Some(s) => {
                    s.found = true;
                    let here: [f32; 3] = std::array::from_fn(|k| at[k] + offset[k]);
                    match s.kept {
                        Some((home, cells)) if !near(home, here, SAME_HOME) => {
                            self.gone += u64::from(cells);
                            (true, None)
                        }
                        kept => (true, kept),
                    }
                }
                None => (false, None),
            });
        }
        C[C_LOOKED].fetch_add(stands.len() as u64, Relaxed);
        C[C_FOUND].fetch_add(stands.iter().filter(|s| s.0).count() as u64, Relaxed);
        self.gone += self.last.values().flatten().filter(|s| !s.found && s.kept.is_some_and(|k| k.1)).count() as u64;
        let anew = match self.made {
            None => true,
            Some(when) => {
                let age = when.elapsed().as_millis();
                offset.iter().zip(STILL_MOST).any(|(o, most)| !(o.abs() < most)) || (self.gone > 0 && age >= STILL_GONE_MS) || age >= STILL_OLD_MS
            }
        };
        if anew {
            self.still.fill(0);
            self.offset = [0.0; 3];
            self.made = Some(Instant::now());
            self.gone = 0;
            stands.iter_mut().for_each(|s| s.1 = None);
            C[C_STILLS].fetch_add(1, Relaxed);
        }
        let offset = self.offset;
        let (add, moving) = (&mut self.add, &mut self.moving);
        add.clear();
        moving.clear();
        for (i, &(still, kept)) in stands.iter().enumerate() {
            if kept.is_none() {
                if still { add.push(i) } else { moving.push(i) }
            }
        }
        let of = |which: &[usize]| -> Vec<&[u32; 16]> { which.iter().map(|&i| &instances[i]).collect() };
        let added = fill_at(&mut self.still, origin, offset, &of(add), bottoms);
        for (&i, p) in add.iter().zip(&added) {
            if *p != Placed::Missing {
                let at = place_of(&instances[i]);
                stands[i].1 = Some((std::array::from_fn(|k| at[k] + offset[k]), *p == Placed::Cells));
            }
        }
        grid.copy_from_slice(&self.still);
        let over = fill_at(grid, origin, offset, &of(moving), bottoms);
        let count = |v: &[Placed], what: Placed| v.iter().filter(|p| **p == what).count() as u64;
        C[C_ADDED].fetch_add(count(&added, Placed::Cells), Relaxed);
        C[C_MOVING].fetch_add(count(&over, Placed::Cells), Relaxed);
        C[C_MISSING].store(count(&added, Placed::Missing) + count(&over, Placed::Missing), Relaxed);
        let placed = stands.iter().filter(|s| s.1.is_some_and(|k| k.1)).count() as u64 + count(&over, Placed::Cells);
        // Keep each surviving name's allocation across grids. The previous
        // entries are no longer needed after matching, and a drive commonly
        // reuses most names at the next top level.
        self.last.values_mut().for_each(Vec::clear);
        for (d, &(_, kept)) in instances.iter().zip(stands.iter()) {
            self.last.entry(name_of(d)).or_default().push(Seen { at: place_of(d), turn: turn_of(d), mask: d[12] >> 24, kept, found: false });
        }
        self.last.retain(|_, seen| {
            // A name can briefly have hundreds of instances. Do not retain
            // that peak allocation indefinitely after the scene changes.
            let keep = seen.len().saturating_mul(4).max(32);
            if seen.capacity() > keep {
                seen.shrink_to(keep);
            }
            !seen.is_empty()
        });
        // A single unusually dense scene should not keep its peak scratch
        // allocations alive throughout the rest of the session.
        let keep = instances.len().saturating_mul(4).max(4096);
        fn trim<T>(v: &mut Vec<T>, keep: usize) {
            if v.capacity() > keep && v.len() < keep {
                v.shrink_to(keep);
            }
        }
        trim(&mut self.moves, keep);
        trim(&mut self.stands, keep);
        trim(&mut self.add, keep);
        trim(&mut self.moving, keep);
        let vote_keep = self.votes.len().saturating_mul(4).max(keep);
        if self.votes.capacity() > vote_keep {
            self.votes.shrink_to(vote_keep);
        }
        (placed, std::array::from_fn(|k| eye[k] - offset[k]))
    }
}

/// What came of an instance.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Placed {
    /// It meets the grid.
    Cells,
    /// It is outside the grid, or the title hides it.
    Nothing,
    /// Its bottom level is not known.
    Missing,
}

/// Places in `grid` (origin: its first cell) every triangle of the instances that meets it; the
/// instances placed.
fn fill(grid: &mut [u64], origin: [i32; 3], instances: &[[u32; 16]], bottoms: &HashMap<u64, Arc<Bottom>>) -> u64 {
    let all: Vec<&[u32; 16]> = instances.iter().collect();
    let placed = fill_at(grid, origin, [0.0; 3], &all, bottoms);
    let count = |what: Placed| placed.iter().filter(|p| **p == what).count() as u64;
    C[C_MISSING].store(count(Placed::Missing), Relaxed);
    count(Placed::Cells)
}

/// Adds to `grid` the instances, moved by `offset`; what came of each. [`threads`] threads take
/// every so manyth instance each, in grids of their own that are joined after.
fn fill_at(grid: &mut [u64], origin: [i32; 3], offset: [f32; 3], instances: &[&[u32; 16]], bottoms: &HashMap<u64, Arc<Bottom>>) -> Vec<Placed> {
    if instances.len() <= FEW {
        return instances.iter().map(|d| place(grid, origin, offset, d, bottoms)).collect();
    }
    let mut out = vec![Placed::Nothing; instances.len()];
    let of = threads();
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..of)
            .map(|t| {
                scope.spawn(move || {
                    lower_priority();
                    let mut own = vec![0u64; 2 * WORDS];
                    let placed: Vec<Placed> =
                        instances.iter().skip(t).step_by(of).map(|d| place(&mut own, origin, offset, d, bottoms)).collect();
                    (own, placed)
                })
            })
            .collect();
        for (t, h) in threads.into_iter().enumerate() {
            let Ok((own, placed)) = h.join() else { continue };
            for (w, o) in grid.iter_mut().zip(own) {
                *w |= o;
            }
            for (i, p) in placed.into_iter().enumerate() {
                out[t + i * of] = p;
            }
        }
    });
    out
}

/// Words of one grid. The grids made here are two in one: every triangle's cells, then those of the
/// opaque ones alone.
const WORDS: usize = NX * NY * NZ / 64;

/// AURA: under a roof the sun goes through what is not opaque (glass, curtains, leaves): the grid has no
/// materials, and a window's pane stopped it like a wall (`LARP_SOFT_RT_VOXEL_PANES=0`: as before).
fn panes_open() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_SOFT_RT_VOXEL_PANES").is_ok_and(|v| v.trim() == "0"))
}

fn filled(grid: &[u64]) -> u64 {
    grid.iter().map(|w| u64::from(w.count_ones())).sum()
}

/// Whether the opaque triangles alone are still a house: half of all the cells, and no more sky over the
/// camera than with the others. Where the title calls a whole building not opaque the sun would come in
/// through its roof.
fn roof_kept(all: &[u64], solid: &[u64], origin: [i32; 3], at: [f32; 3]) -> bool {
    2 * filled(solid) >= filled(all) && open_above(solid, origin, at) <= open_above(all, origin, at) + 0.1
}

/// Adds one instance, moved by `offset`, to `grid`.
fn place(grid: &mut [u64], origin: [i32; 3], offset: [f32; 3], d: &[u32; 16], bottoms: &HashMap<u64, Arc<Bottom>>) -> Placed {
    let lo = origin.map(|o| o as f32 * CELL);
    let hi = [lo[0] + NX as f32 * CELL, lo[1] + NY as f32 * CELL, lo[2] + NZ as f32 * CELL];
    let outside = |c: [f32; 3], r: f32| !c.iter().all(|v| v.is_finite()) || (0..3).any(|k| c[k] + r < lo[k] || c[k] - r > hi[k]);
    // InstanceID (24) | InstanceMask (8) at +48.
    let blas = u64::from(d[14]) | u64::from(d[15]) << 32;
    if d[12] >> 24 == 0 || blas == 0 {
        return Placed::Nothing;
    }
    let Some(b) = bottoms.get(&blas) else { return Placed::Missing };
    let mut m: [f32; 12] = std::array::from_fn(|i| f32::from_bits(d[i]));
    for k in 0..3 {
        m[4 * k + 3] += offset[k];
    }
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
        return Placed::Nothing;
    }
    // An instance can call all of its triangles opaque (4) or none (8).
    let flags = d[13] >> 24;
    for (n, (run, &(centre, radius))) in b.tris.chunks(RUN).zip(&b.runs).enumerate() {
        if outside(at(centre), radius * scale + CELL) {
            continue;
        }
        for (k, t) in run.iter().enumerate() {
            let opaque = flags & 8 == 0 && (flags & 4 != 0 || n * RUN + k < b.opaque);
            let corner = |i: usize| -> [f32; 3] { at(std::array::from_fn(|k| b.lo[k] + f32::from(t[3 * i + k]) * b.step[k])) };
            let (p, q, s) = (corner(0), corner(1), corner(2));
            if (0..3).any(|k| p[k].max(q[k]).max(s[k]) < lo[k] || p[k].min(q[k]).min(s[k]) > hi[k]) {
                continue;
            }
            sample(p, q, s, |cell| {
                let x = i64::from(cell[0]) - i64::from(origin[0]);
                let y = i64::from(cell[1]) - i64::from(origin[1]);
                let z = i64::from(cell[2]) - i64::from(origin[2]);
                if (0..NX as i64).contains(&x) && (0..NY as i64).contains(&y) && (0..NZ as i64).contains(&z) {
                    let i = (z as usize * NY + y as usize) * NX + x as usize;
                    grid[i / 64] |= 1 << (i % 64);
                    if opaque {
                        grid[WORDS + i / 64] |= 1 << (i % 64);
                    }
                }
            });
        }
    }
    Placed::Cells
}

/// A bottom level's triangles, quantised in its bounds; `None` if none could be read.
fn shape(geos: &[Geo], triangles: u64) -> Option<Bottom> {
    let mut all: Vec<[[f32; 3]; 3]> = Vec::with_capacity((triangles as usize).min(MOST_IN_ONE));
    let mut opaque = None;
    for g in geos.iter().filter(|g| g.opaque).chain(geos.iter().filter(|g| !g.opaque)) {
        if !g.opaque {
            opaque.get_or_insert(all.len());
        }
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
    let opaque = opaque.unwrap_or(tris.len());
    Some(Bottom { lo, step, tris, opaque, triangles, centre, radius, runs })
}

/// The cells a triangle touches: points over it no further apart than 0.7 of a cell (at most
/// 48 steps a side).
fn sample(a: [f32; 3], b: [f32; 3], c: [f32; 3], mut out: impl FnMut([i32; 3])) {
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
            out(p.map(|x| (x / CELL).floor() as i32));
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
        see_through_cells = now(C_PANES),
        instances_placed = now(C_PLACED),
        instances_without_cells = now(C_MISSING),
        still_grids = take(C_STILLS),
        still_added = take(C_ADDED),
        moving_placed = take(C_MOVING),
        found_again = format_args!("{}%", take(C_FOUND) * 100 / take(C_LOOKED).max(1)),
        formats_skipped = take(C_SKIPPED_FORMAT),
        unreadable_vertices = take(C_UNREADABLE_VERTICES),
        unreadable_indices = take(C_UNREADABLE_INDICES),
        dropped = take(C_DROPPED),
        grids_passed = take(C_TOPS_PASSED),
        full = take(C_FULL),
        no_camera = take(C_NO_CAMERA),
        outdoors = ?outdoors(),
        eye = ?camera.map(|m| [m[3][0], m[3][1], m[3][2]]),
        "ray tracing proxies (phase 2a): the voxel grid about the instances' origin (the camera)"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_reuse_scratch_and_release_a_large_peak() {
        let eye = [1010.0, 2020.0, 0.0];
        let (instances, bottoms) = scene(eye, [1012.25, 2020.75, 0.25]);
        let mut layers = Layers::new();
        let mut grid = vec![0u64; 2 * WORDS];
        layers.top(&mut grid, ORIGIN, &instances, eye, &bottoms);
        layers.top(&mut grid, ORIGIN, &instances, eye, &bottoms);
        let stands = layers.stands.as_ptr();
        let moves = layers.moves.as_ptr();
        layers.top(&mut grid, ORIGIN, &instances, eye, &bottoms);
        assert_eq!(stands, layers.stands.as_ptr());
        assert_eq!(moves, layers.moves.as_ptr());
        layers.moves.reserve(65536);
        layers.votes.reserve(65536);
        layers.stands.reserve(65536);
        layers.add.reserve(65536);
        layers.moving.reserve(65536);
        layers.top(&mut grid, ORIGIN, &[], eye, &bottoms);
        assert!(layers.moves.capacity() < 65536 && layers.votes.capacity() < 65536);
        assert!(layers.stands.capacity() < 65536 && layers.add.capacity() < 65536 && layers.moving.capacity() < 65536);
    }

    #[test]
    fn layers_reuse_live_name_storage_and_remove_departed_names() {
        let eye = [0.0; 3];
        let (instances, bottoms) = scene(eye, [0.0; 3]);
        let mut layers = Layers::new();
        let mut grid = vec![0u64; 2 * WORDS];
        layers.top(&mut grid, ORIGIN, &instances, eye, &bottoms);
        let departed = name_of(&instances[0]);
        let surviving = name_of(&instances[1]);
        let allocation = layers.last[&surviving].as_ptr();
        layers.top(&mut grid, ORIGIN, &instances[1..], eye, &bottoms);
        assert!(!layers.last.contains_key(&departed));
        assert_eq!(layers.last[&surviving].as_ptr(), allocation);
        assert!(layers.last[&surviving].iter().all(|seen| !seen.found));
    }

    #[test]
    fn layers_release_excess_name_capacity_after_a_peak() {
        let eye = [0.0; 3];
        let (instances, bottoms) = scene(eye, [0.0; 3]);
        let mut layers = Layers::new();
        let mut grid = vec![0u64; 2 * WORDS];
        layers.top(&mut grid, ORIGIN, &instances, eye, &bottoms);
        let name = name_of(&instances[0]);
        let seen = layers.last.get_mut(&name).unwrap();
        seen.reserve(256);
        let peak = seen.capacity();
        layers.top(&mut grid, ORIGIN, &instances, eye, &bottoms);
        assert!(layers.last[&name].capacity() < peak);
    }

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
        sample([0.0, 0.0, 0.1], [4.0, 0.0, 0.1], [0.0, 4.0, 0.1], |c| out.push(c));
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
        let b = Arc::new(Bottom { lo, step, opaque: tris.len(), tris, triangles: 1, centre: [0.0, 0.0, -1.2], radius: 7.1, runs });
        let mut bottoms = HashMap::new();
        bottoms.insert(0x2000u64, b);
        let mut d = [0u32; 16];
        for (i, v) in [1.0f32, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0].iter().enumerate() {
            d[i] = v.to_bits();
        }
        d[12] = 0xFF << 24;
        d[14] = 0x2000;
        let mut grid = vec![0u64; 2 * WORDS];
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

    /// A house of walls, a roof and a floor with a window in one wall: the sun goes through the pane and not
    /// through the roof; and where nothing is called opaque all of it stands.
    #[test]
    fn the_sun_goes_through_a_pane_and_not_through_a_roof() {
        let quad = |a: [f32; 3], b: [f32; 3], c: [f32; 3], e: [f32; 3]| vec![[a, b, c], [b, e, c]];
        let (w, h) = (6.0, 3.0);
        let mut walls = quad([-w, -w, h], [w, -w, h], [-w, w, h], [w, w, h]);
        walls.extend(quad([-w, -w, -1.5], [w, -w, -1.5], [-w, w, -1.5], [w, w, -1.5]));
        for s in [-w, w] {
            walls.extend(quad([s, -w, -1.5], [s, w, -1.5], [s, -w, h], [s, w, h]));
        }
        walls.extend(quad([-w, -w, -1.5], [w, -w, -1.5], [-w, -w, h], [w, -w, h]));
        let pane = quad([-w, w, -1.5], [w, w, -1.5], [-w, w, h], [w, w, h]);
        let place_of = |opaque: usize, flags: u32| {
            let all: Vec<[[f32; 3]; 3]> = walls.iter().chain(&pane).copied().collect();
            let (lo, step) = ([-w, -w, -1.5], [2.0 * w / 65535.0, 2.0 * w / 65535.0, 4.5 / 65535.0]);
            let tris: Vec<[u16; 9]> = all.iter().map(|c| std::array::from_fn(|i| ((c[i / 3][i % 3] - lo[i % 3]) / step[i % 3]).round() as u16)).collect();
            let runs = runs_of(lo, step, &tris);
            let b = Bottom { lo, step, opaque, triangles: tris.len() as u64, tris, centre: [0.0; 3], radius: 20.0, runs };
            let mut d = [0u32; 16];
            for i in [0, 5, 10] {
                d[i] = 1.0f32.to_bits();
            }
            (d[12], d[13], d[14]) = (0xFF << 24, flags << 24, 0x2000);
            let mut grid = vec![0u64; 2 * WORDS];
            fill(&mut grid, ORIGIN, &[d], &HashMap::from([(0x2000u64, Arc::new(b))]));
            grid
        };
        let at = |grid: &[u64], p: [f32; 3]| {
            let q: [usize; 3] = std::array::from_fn(|k| ((p[k] / CELL).floor() as i32 - ORIGIN[k]) as usize);
            let i = (q[2] * NY + q[1]) * NX + q[0];
            grid[i / 64] >> (i % 64) & 1 == 1
        };
        let eye = [0.0, 0.0, 0.2];
        let grid = place_of(walls.len(), 0);
        let (all, solid) = grid.split_at(WORDS);
        let (window, roof) = ([0.0, w, 0.2], [0.0, 0.0, h]);
        assert!(at(all, window) && at(all, roof) && !at(solid, window) && at(solid, roof));
        assert!(roof_kept(all, solid, ORIGIN, eye));
        // An instance that says all of it is opaque, or none, is taken at its word.
        assert!(at(&place_of(walls.len(), 4)[WORDS..], window));
        let none = place_of(walls.len(), 8);
        assert!(filled(&none[WORDS..]) == 0 && !roof_kept(&none[..WORDS], &none[WORDS..], ORIGIN, eye));
        // The roof alone not opaque: the sun stays out.
        let mut bare = grid.clone();
        (0..WORDS).filter(|i| i * 64 / (NX * NY) >= 38).for_each(|i| bare[WORDS + i] = 0);
        assert!(!roof_kept(&bare[..WORDS], &bare[WORDS..], ORIGIN, eye));
    }

    /// Boxes of a metre on a floor: each a bottom level of its own, 300 of them, and the camera's
    /// space: the instances less `eye`.
    fn scene(eye: [f32; 3], car: [f32; 3]) -> (Vec<[u32; 16]>, HashMap<u64, Arc<Bottom>>) {
        let tris: Vec<[u16; 9]> = vec![[0, 0, 0, 65535, 0, 0, 0, 65535, 0], [0, 0, 65535, 65535, 0, 65535, 0, 65535, 65535]];
        let (lo, step) = ([-0.5f32; 3], [1.0 / 65535.0f32; 3]);
        let runs = runs_of(lo, step, &tris);
        let b = Arc::new(Bottom { lo, step, opaque: tris.len(), tris, triangles: 2, centre: [0.0; 3], radius: 0.87, runs });
        let mut instances = Vec::new();
        let mut bottoms = HashMap::new();
        let mut put = |n: u64, at: [f32; 3]| {
            let mut d = [0u32; 16];
            for (i, v) in [1.0, 0.0, 0.0, at[0] - eye[0], 0.0, 1.0, 0.0, at[1] - eye[1], 0.0, 0.0, 1.0, at[2] - eye[2]].iter().enumerate() {
                d[i] = (*v as f32).to_bits();
            }
            d[12] = 0xFF << 24;
            d[14] = 0x1000 + n as u32;
            bottoms.insert(0x1000 + n, b.clone());
            instances.push(d);
        };
        for n in 0..300u64 {
            put(n, [1000.25 + (n % 20) as f32 * 3.0, 2000.25 + (n / 20) as f32 * 3.0, 0.25]);
        }
        put(999, car);
        // The title's order, and with it the ids, changes from one top level to the next.
        let n = instances.len();
        let mut turned = Vec::with_capacity(n);
        for i in 0..n {
            let mut d = instances[(i * 11 + (eye[0] * 13.0) as usize) % n];
            d[12] |= i as u32;
            turned.push(d);
        }
        (turned, bottoms)
    }

    const ORIGIN: [i32; 3] = [-((NX / 2) as i32), -((NY / 2) as i32), -((NZ / 2) as i32)];

    /// The cells of a grid made about `eye`, in the world.
    fn cells_about(grid: &[u64], eye: [f32; 3]) -> Vec<[i32; 3]> {
        let mut out = Vec::new();
        for i in 0..NX * NY * NZ {
            if grid[i / 64] >> (i % 64) & 1 == 1 {
                let c = [(i % NX) as i32, (i / NX % NY) as i32, (i / NX / NY) as i32];
                out.push(std::array::from_fn(|k| ((((c[k] + ORIGIN[k]) as f32 + 0.5) * CELL + eye[k]) / CELL).floor() as i32));
            }
        }
        out.sort_unstable();
        out
    }

    #[test]
    fn what_stands_still_is_placed_once_and_what_moves_each_time() {
        let mut layers = Layers::new();
        let mut grid = vec![0u64; 2 * WORDS];
        let mut whole = vec![0u64; 2 * WORDS];
        let mut stills = 0;
        for step in 0..40 {
            // The camera drives 1.5 m a top level along x, a car ahead of it.
            let eye = [1010.0 + 1.5 * step as f32, 2020.0, 0.0];
            let car = [eye[0] + 6.25, 2020.75, 0.25];
            // The instances' origin drifts from the camera.
            let about = [eye[0] + 0.1 * step as f32, eye[1], eye[2]];
            let (instances, bottoms) = scene(about, car);
            let before = layers.made;
            let (placed, made) = layers.top(&mut grid, ORIGIN, &instances, eye, &bottoms);
            stills += u32::from(before != layers.made);
            assert!((eye[0] - made[0]).abs() < STILL_MOST[0]);
            // What the shaders' shift makes of the camera: the grid's own origin.
            let made: [f32; 3] = std::array::from_fn(|k| about[k] - (eye[k] - made[k]));
            // As a grid placed whole about the same point.
            let (about, bottoms) = scene(made, car);
            whole.fill(0);
            assert_eq!(fill(&mut whole, ORIGIN, &about, &bottoms), placed, "step {step}");
            assert_eq!(cells_about(&grid, made), cells_about(&whole, made), "step {step}");
            let ahead = [car[0], car[1], 0.0].map(|v| (v / CELL).floor() as i32);
            assert!(cells_about(&grid, made).iter().any(|c| c[0] == ahead[0] && c[1] == ahead[1]), "the car is not where it is");
            if step >= 2 && before == layers.made {
                let kept = layers.last.values().flatten().filter(|s| s.kept.is_some()).count();
                assert_eq!(kept, 300);
            }
        }
        assert!((5..=8).contains(&stills), "{stills} still grids");
    }

    #[test]
    fn what_leaves_its_place_is_not_left_behind() {
        let mut layers = Layers::new();
        let mut grid = vec![0u64; 2 * WORDS];
        let eye = [1010.0, 2020.0, 0.0];
        let parked = [1012.25, 2020.75, 0.25];
        for _ in 0..3 {
            let (instances, bottoms) = scene(eye, parked);
            layers.top(&mut grid, ORIGIN, &instances, eye, &bottoms);
        }
        assert_eq!(layers.gone, 0);
        let (instances, bottoms) = scene(eye, [1015.25, 2020.75, 0.25]);
        layers.top(&mut grid, ORIGIN, &instances, eye, &bottoms);
        assert_eq!(layers.gone, 1);
        // A second on, the still grid is made without it.
        layers.made = layers.made.map(|t| t - std::time::Duration::from_millis(1100));
        let (_, made) = layers.top(&mut grid, ORIGIN, &instances, eye, &bottoms);
        let mut whole = vec![0u64; 2 * WORDS];
        fill(&mut whole, ORIGIN, &instances, &bottoms);
        assert_eq!(cells_about(&grid, made), cells_about(&whole, eye));
    }

    /// The time of a drive's grids, whole and in layers: `cargo test --release -- --ignored --nocapture layers_cost`.
    #[test]
    #[ignore = "a measurement"]
    fn layers_cost() {
        // 1200 pieces of 1500 triangles (3 m surfaces) over 120 x 120 m, 40 of them moving.
        let mut seed = 1u32;
        let mut random = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as f32 / u32::MAX as f32
        };
        let (lo, step) = ([-1.5f32; 3], [3.0 / 65535.0f32; 3]);
        let tris: Vec<[u16; 9]> = (0..1500)
            .map(|_| {
                let c: [f32; 3] = std::array::from_fn(|_| random() * 60000.0);
                std::array::from_fn(|i| (c[i % 3] + random() * 5000.0) as u16)
            })
            .collect();
        let runs = runs_of(lo, step, &tris);
        let b = Arc::new(Bottom { lo, step, opaque: tris.len(), tris, triangles: 1500, centre: [0.0; 3], radius: 2.6, runs });
        let spots: Vec<[f32; 3]> = (0..1200).map(|_| [random() * 120.0 - 60.0, random() * 120.0 - 60.0, random() * 8.0]).collect();
        let bottoms: HashMap<u64, Arc<Bottom>> = (0..1200u64).map(|n| (0x1000 + n, b.clone())).collect();
        for speed in [0.0f32, 1.0, 3.0, 6.0] {
            let mut layers = Layers::new();
            let mut grid = vec![0u64; 2 * WORDS];
            let mut spent = [0.0f64; 2];
            for t in 0..30 {
                let x = speed * t as f32;
                let instances: Vec<[u32; 16]> = spots
                    .iter()
                    .enumerate()
                    .map(|(n, at)| {
                        let mut d = [0u32; 16];
                        [d[0], d[5], d[10]] = [1.0f32.to_bits(); 3];
                        d[3] = (at[0] - x + if n < 40 { 2.0 * t as f32 } else { 0.0 }).to_bits();
                        (d[7], d[11], d[12], d[14]) = (at[1].to_bits(), at[2].to_bits(), 0xFF << 24 | (n as u32 * 7 + t) % 1200, 0x1000 + n as u32);
                        d
                    })
                    .collect();
                let began = Instant::now();
                grid.fill(0);
                fill(&mut grid, ORIGIN, &instances, &bottoms);
                let whole = began.elapsed().as_secs_f64();
                let began = Instant::now();
                layers.top(&mut grid, ORIGIN, &instances, [x, 0.0, 0.0], &bottoms);
                if t >= 2 {
                    spent[0] += whole;
                    spent[1] += began.elapsed().as_secs_f64();
                }
            }
            println!("{speed} m a grid ({} m/s): whole {:.2} ms, in layers {:.2} ms", speed * 5.0, spent[0] / 28e-3, spent[1] / 28e-3);
        }
    }

    #[test]
    fn small_processors_place_fewer_grids() {
        assert_eq!((pace_of(8), pace_of(12), pace_of(16)), (PACE_SMALL, PACE_SMALL, PACE));
        assert_eq!((spaced(200, 20), spaced(200, 150), spaced(200, 600)), (200, 600, 1500));
    }

    /// Half a second under a sign leaves a street a street; the same light at any rate of calls.
    #[test]
    fn the_place_changes_slowly() {
        let under = |calls: usize, s: f32| (0..calls).fold(1.0, |v, _| settle(v, 0.0, s / calls as f32));
        assert!(under(1, 0.5) > 0.5);
        assert!(under(1, 3.0) < 0.15);
        assert!((under(1, 1.0) - under(60, 1.0)).abs() < 1e-4);
    }

    #[test]
    fn a_roof_hides_the_sky() {
        let mut grid = vec![0u64; 2 * WORDS];
        assert_eq!(open_above(&grid, ORIGIN, [0.3, 0.3, 0.3]), 1.0);
        // A floor under the camera changes nothing, a roof of 20 m across 2.5 m over it does.
        let mut slab = |z: usize, half: usize| {
            for y in NY / 2 - half..NY / 2 + half {
                for x in NX / 2 - half..NX / 2 + half {
                    let i = (z * NY + y) * NX + x;
                    grid[i / 64] |= 1 << (i % 64);
                }
            }
        };
        slab(NZ / 2 - 3, 60);
        slab(NZ / 2 + 5, 20);
        assert_eq!(open_above(&grid, ORIGIN, [0.3, 0.3, 0.3]), 0.0);
    }

    /// A bridge's deck, 6 m up and 40 m across, over open sides: none of the sky above, some
    /// of it aside; walls round the same place shut it.
    #[test]
    fn a_bridge_is_open_at_its_sides() {
        let mut grid = vec![0u64; 2 * WORDS];
        let mut set = |x: usize, y: usize, z: usize| {
            let i = (z * NY + y) * NX + x;
            grid[i / 64] |= 1 << (i % 64);
        };
        for y in NY / 2 - 40..NY / 2 + 40 {
            for x in NX / 2 - 40..NX / 2 + 40 {
                set(x, y, NZ / 2 + 12);
            }
        }
        let bridge = |grid: &[u64]| sky_open(grid, ORIGIN, [0.3, 0.3, 0.3]);
        let open = bridge(&grid);
        assert!(open_above(&grid, ORIGIN, [0.3, 0.3, 0.3]) == 0.0 && open > 0.3 && open <= 0.7, "{open}");
        for z in NZ / 2..NZ / 2 + 12 {
            for k in NX / 2 - 40..NX / 2 + 40 {
                for (x, y) in [(k, NY / 2 - 40), (k, NY / 2 + 39), (NX / 2 - 40, k), (NX / 2 + 39, k)] {
                    let i = (z * NY + y) * NX + x;
                    grid[i / 64] |= 1 << (i % 64);
                }
            }
        }
        assert_eq!(bridge(&grid), 0.0);
    }

    #[test]
    fn far_or_broken_triangles_are_left_out() {
        let mut out = Vec::new();
        sample([f32::NAN, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], |c| out.push(c));
        sample([2e6, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], |c| out.push(c));
        assert!(out.is_empty());
    }
}
