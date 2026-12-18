//! AURA: what the PC was doing around a long frame, for the log.
//!
//! The `hitch` line says in which of the layer's waits a frame's time went, not why the PC was slow:
//! half of the freezes of v9 and v10 came while another program wrote a video to the game's disk,
//! which only the clock showed. A thread of its own looks at the disk, this process and the memory
//! four times a second; the frame's thread only leaves the length of a long frame for it.

use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Ioctl::{DISK_PERFORMANCE, IOCTL_DISK_PERFORMANCE};
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessIoCounters, IO_COUNTERS};

/// Frames as long as this are looked into.
const LONG_MS: u32 = 150;
const EVERY: Duration = Duration::from_millis(250);
/// Looks kept: the ten seconds before.
const KEPT: usize = 40;

/// The longest such frame since the last look.
static LONG: AtomicU32 = AtomicU32::new(0);

/// At each frame presented, `ms` after the one before.
#[inline(always)]
pub(crate) fn frame(ms: u32) {
    if ms >= LONG_MS {
        LONG.fetch_max(ms, Relaxed);
    }
    static STARTED: OnceLock<()> = OnceLock::new();
    STARTED.get_or_init(|| {
        if let Err(e) = std::thread::Builder::new().name("aura-blackbox".into()).spawn(watch) {
            tracing::warn!(error = %e, "hitch context: no thread for it");
        }
    });
}

/// Running totals at one moment.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Look {
    /// Bytes this process read and wrote, whatever the disk.
    read: u64,
    wrote: u64,
    /// Bytes read from and written to the game's disk by all, and how many requests wait on it.
    disk_read: u64,
    disk_wrote: u64,
    queue: u32,
    faults: u64,
    pipelines: u64,
    free: u64,
}

/// The volume the program is on, opened for its counters alone (which takes no rights).
struct Disk(HANDLE);

impl Disk {
    fn open() -> Option<Self> {
        let exe = std::env::current_exe().ok()?;
        let letter = exe.to_str()?.trim_start_matches(r"\\?\").chars().next().filter(char::is_ascii_alphabetic)?;
        let path: Vec<u16> = format!(r"\\.\{letter}:").encode_utf16().chain([0]).collect();
        // SAFETY: a path that ends in a zero; no other pointers.
        let handle =
            unsafe { CreateFileW(path.as_ptr(), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, std::ptr::null(), OPEN_EXISTING, 0, std::ptr::null_mut()) };
        (handle != INVALID_HANDLE_VALUE).then_some(Self(handle))
    }

    /// Bytes read, bytes written, requests waiting.
    fn read(&self) -> Option<(u64, u64, u32)> {
        // SAFETY: plain numbers.
        let mut p: DISK_PERFORMANCE = unsafe { std::mem::zeroed() };
        let mut n = 0;
        // SAFETY: our handle, and an answer of the size given.
        let ok = unsafe {
            DeviceIoControl(self.0, IOCTL_DISK_PERFORMANCE, std::ptr::null(), 0, (&raw mut p).cast(), size_of_val(&p) as u32, &mut n, std::ptr::null_mut())
        };
        (ok != 0).then_some((p.BytesRead as u64, p.BytesWritten as u64, p.QueueDepth))
    }
}

impl Drop for Disk {
    fn drop(&mut self) {
        // SAFETY: our own handle.
        unsafe { CloseHandle(self.0) };
    }
}

fn look(disk: Option<&Disk>) -> Look {
    // SAFETY: plain numbers, filled by the calls below for this process.
    let (mut io, mut memory): (IO_COUNTERS, PROCESS_MEMORY_COUNTERS) = unsafe { std::mem::zeroed() };
    memory.cb = size_of_val(&memory) as u32;
    // SAFETY: as above.
    unsafe {
        GetProcessIoCounters(GetCurrentProcess(), &mut io);
        K32GetProcessMemoryInfo(GetCurrentProcess(), &mut memory, memory.cb);
    }
    let (disk_read, disk_wrote, queue) = disk.and_then(Disk::read).unwrap_or_default();
    Look {
        read: io.ReadTransferCount,
        wrote: io.WriteTransferCount,
        disk_read,
        disk_wrote,
        queue,
        faults: memory.PageFaultCount.into(),
        pipelines: crate::pipeline::host_counts()[0],
        free: crate::host::available_physical_ram().unwrap_or(u64::MAX),
    }
}

/// What stands out between two looks, in plain words; the log line's end.
fn suspects(from: &Look, to: &Look, seconds: f64) -> Vec<&'static str> {
    const MB: f64 = 1e6;
    let rate = |a: u64, b: u64| b.saturating_sub(a) as f64 / MB / seconds.max(0.1);
    let others_wrote = rate(from.disk_wrote, to.disk_wrote) - rate(from.wrote, to.wrote);
    let mut out = Vec::new();
    if others_wrote > 20.0 {
        out.push("another program writing to the game's disk (a video being saved?)");
    }
    if rate(from.read, to.read) > 150.0 {
        out.push("the game reading a lot from the disk");
    }
    if to.queue >= 8 {
        out.push("a long queue at the disk");
    }
    if to.pipelines.saturating_sub(from.pipelines) >= 3 {
        out.push("pipelines being made");
    }
    if to.free < 700_000_000 {
        out.push("little memory free");
    }
    if out.is_empty() {
        out.push("none of disk, pipelines and memory");
    }
    out
}

fn watch() {
    let disk = Disk::open();
    let mut looks: std::collections::VecDeque<(Instant, Look)> = Default::default();
    loop {
        std::thread::sleep(EVERY);
        let (now, new) = (Instant::now(), look(disk.as_ref()));
        looks.push_back((now, new));
        if looks.len() > KEPT {
            looks.pop_front();
        }
        let long = LONG.swap(0, Relaxed);
        if long == 0 || crate::pipeline::startup_active() {
            continue;
        }
        // From half a second before the frame began.
        let reach = Duration::from_millis(u64::from(long) + 500) + EVERY;
        let Some(&(then, from)) = looks.iter().find(|(at, _)| now.duration_since(*at) <= reach) else { continue };
        let seconds = now.duration_since(then).as_secs_f64();
        let mb = |a: u64, b: u64| b.saturating_sub(a) as f64 / 1e6;
        tracing::warn!(
            "hitch context: a frame of {long} ms; in the {seconds:.1} s around it: the game read {:.0} MB and wrote {:.1}; its disk{} gave {:.0} MB and took {:.0} from all programs, {} waiting; {} page faults, {} pipelines made, {:.1} GB of memory free. Suspects: {}",
            mb(from.read, new.read),
            mb(from.wrote, new.wrote),
            if disk.is_some() { "" } else { " (not readable)" },
            mb(from.disk_read, new.disk_read),
            mb(from.disk_wrote, new.disk_wrote),
            new.queue,
            new.faults.saturating_sub(from.faults),
            new.pipelines.saturating_sub(from.pipelines),
            new.free as f64 / 1e9,
            suspects(&from, &new, seconds).join(", "),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_video_saved_beside_the_game_is_named() {
        let quiet = Look { free: 4_000_000_000, ..Default::default() };
        assert_eq!(suspects(&quiet, &quiet, 1.0), ["none of disk, pipelines and memory"]);
        let saved = Look { disk_wrote: 300_000_000, ..quiet };
        assert!(suspects(&quiet, &saved, 2.0)[0].contains("another program"));
        // The game's own writes are not another's.
        let own = Look { wrote: 300_000_000, ..saved };
        assert_eq!(suspects(&quiet, &own, 2.0), ["none of disk, pipelines and memory"]);
    }

    /// The counters answer without any rights asked for.
    #[test]
    fn this_pc_answers() {
        let disk = Disk::open().expect("the volume of the test");
        let (read, wrote, _) = disk.read().expect("its counters");
        assert!(read + wrote > 0);
        assert!(look(Some(&disk)).faults > 0);
    }
}
