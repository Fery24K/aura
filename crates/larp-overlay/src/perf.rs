//! The F9 performance panel: compact, or with everything. AURA: the look of before 0.8.0
//! ([`crate::classic`]).

use crate::canvas::Picture;
use crate::classic::{Band, Panel, Row, Tone, row, span};
use crate::geometry::Size;
use crate::theme::Theme;
use crate::{Vram, count};

/// Wide enough for a bar of three pixels for each of the graph's frames.
const COLUMNS: usize = 30;
/// The frames the graph shows.
const GRAPH: usize = COLUMNS * 4;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PerfView {
    /// The PC's date and time, to see when a moment was against the log's lines.
    pub clock: String,
    /// The title's own frames a second, over the last second.
    pub fps: Option<f32>,
    pub frame_ms: Option<f32>,
    /// The last frames' times in milliseconds, oldest first.
    pub frames_ms: Vec<f32>,
    /// What reaches the screen while frame generation runs.
    pub frame_generation: Option<FrameGeneration>,
    /// The size rendered at and the size put out.
    pub render: Option<([u32; 2], [u32; 2])>,
    pub lows: Option<Lows>,
    /// Everything else; `None` draws the compact panel.
    pub full: Option<Box<Full>>,
}

/// The last minute's slowest frames, as frame times.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lows {
    pub one_percent_ms: f32,
    pub tenth_percent_ms: f32,
    pub longest_ms: f32,
}

/// Estimated from the presents.
#[derive(Debug, Clone, PartialEq)]
pub struct FrameGeneration {
    pub backend: String,
    pub ratio: f32,
    pub fps: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Full {
    pub gpu_percent: Option<f32>,
    pub copied_mb: Option<f32>,
    pub cpu: Option<Cpu>,
    pub ram: u64,
    pub vram: Option<Vram>,
    /// The PC's memory shared with the card: used and budget.
    pub shared: Option<(u64, u64)>,
    pub frame_warp: Option<FrameWarp>,
    pub pipelines: Pipelines,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cpu {
    /// Of all processors, in percent: this process and the whole PC.
    pub own: f32,
    pub pc: f32,
    /// Of one processor.
    pub busiest_thread: Option<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FrameWarp {
    Active { input_age_ms: f32, gpu_ms: f32, degrees: f32 },
    /// "Ready", or why it does not run.
    Note { text: String, problem: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pipelines {
    pub ready: u64,
    pub making: u64,
    pub queued: u64,
}

/// A label at the left and its value at the right edge.
fn line(label: &str, value: impl Into<String>, tone: Tone) -> Row {
    let value = value.into();
    row(Band::Plain, vec![span(0, label, Tone::Dim), span(COLUMNS.saturating_sub(value.chars().count()), value, tone)])
}

/// A value over what is good is in the warning's colour.
fn warn(over: bool) -> Tone {
    if over { Tone::Later } else { Tone::Value }
}

/// A frame time as the rate it makes and itself, in the columns every such row shares, the time with a
/// decimal under 100 ms.
fn rate_and_time(ms: f32) -> String {
    let time = if ms < 99.95 { format!("{ms:.1}") } else { format!("{ms:.0}") };
    format!("{:>3.0} fps {time:>6} ms", 1000.0 / ms.max(0.001))
}

fn gb(bytes: u64) -> f64 {
    bytes as f64 / f64::from(1u32 << 30)
}

/// GB with a decimal from 1 GB on, else MB.
fn size(bytes: u64) -> String {
    if bytes >= 1 << 30 { format!("{:.1} GB", gb(bytes)) } else { format!("{} MB", bytes >> 20) }
}

/// The card's memory by its pools: a bar of them stacked, on a scale whose whole width is the larger of
/// the budget and what is used, with a mark at the budget; then a row for each, with a bar of its share.
fn memory(rows: &mut Vec<Row>, v: &Vram) {
    let named = v.pools.iter().fold(0u64, |sum, p| sum.saturating_add(p.bytes));
    let scale = v.budget.max(v.used).max(named).max(1) as f32;
    let share = |bytes: u64| bytes as f32 / scale;
    let parts = v.pools.iter().map(|p| (share(p.bytes), Tone::Rgb(p.colour))).collect();
    rows.push(row(Band::Meter { parts, mark: Some(share(v.budget)), thick: 4.0 }, Vec::new()));
    for p in &v.pools {
        let value = size(p.bytes);
        rows.push(row(Band::Plain, vec![
            span(0, crate::classic::cut(&p.name, COLUMNS - 9), Tone::Rgb(p.colour)),
            span(COLUMNS - value.len().min(COLUMNS), value, Tone::Text),
        ]));
        rows.push(row(Band::Meter { parts: vec![(share(p.bytes), Tone::Rgb(p.colour))], mark: None, thick: 2.0 }, Vec::new()));
    }
}

impl PerfView {
    fn panel(&self) -> Panel {
        let mut head = Vec::new();
        let fps = self.fps.filter(|f| f.is_finite());
        let rate = fps.map_or_else(|| "-".to_owned(), |f| format!("{:.0}", f.min(99999.0)));
        let mut after = rate.len() * 2 + 1;
        head.push(span(0, rate, if fps.is_some() { Tone::Heading } else { Tone::Dim }));
        if let Some(fg) = &self.frame_generation {
            let shown = format!("({:.0})", fg.fps);
            let width = shown.len();
            head.push(span(after, shown, Tone::Now));
            after += width + 1;
        }
        head.push(span(after, "fps", Tone::Dim));
        if let Some(ms) = self.frame_ms.filter(|ms| ms.is_finite()) {
            let ms = format!("{ms:.1} ms");
            head.push(span(COLUMNS.saturating_sub(ms.len()), ms, Tone::Value));
        }
        let mut rows = vec![row(Band::Head, head), line("Hora", self.clock.as_str(), Tone::Value)];
        if let Some(([rw, rh], [ow, oh])) = self.render {
            rows.push(line("Render", format!("{rw}x{rh} > {ow}x{oh}"), Tone::Value));
        }
        let low = |label, ms: Option<f32>, tone| match ms {
            Some(ms) => line(label, rate_and_time(ms), tone),
            None => line(label, "-", Tone::Dim),
        };
        let one = low("1% low", self.lows.map(|l| l.one_percent_ms), Tone::Value);
        let Some(full) = &self.full else {
            rows.push(one);
            return Panel::small(COLUMNS, rows);
        };
        // A bar each, the top of the graph the longest (at least 33.3 ms, a frame at 30 fps); one more
        // than half again as long as the median is a hitch.
        let frames = &self.frames_ms[self.frames_ms.len().saturating_sub(GRAPH)..];
        let mut sorted = frames.to_vec();
        sorted.sort_by(f32::total_cmp);
        let median = sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
        let top = frames.iter().copied().filter(|ms| ms.is_finite()).fold(1000.0 / 30.0, f32::max);
        let bars = frames.iter().map(|&ms| ((ms / top).clamp(0.0, 1.0), warn(ms > 1.5 * median))).collect();
        rows.push(row(Band::Bars(bars), Vec::new()));
        rows.push(one);
        rows.push(low("0.1% low", self.lows.map(|l| l.tenth_percent_ms), Tone::Value));
        rows.push(low("longest", self.lows.map(|l| l.longest_ms), Tone::Dim));
        if let Some(busy) = full.gpu_percent {
            let copied = full.copied_mb.map_or_else(String::new, |mb| format!("  {mb:.0} MB/frame"));
            rows.push(line("GPU", format!("{busy:.0}%{copied}"), Tone::Value));
        }
        // Near 100% of the whole PC, or of one processor for a thread, it is the limit and not the card.
        if let Some(cpu) = full.cpu {
            rows.push(line("CPU", format!("{:.0}%  PC {:.0}%", cpu.own, cpu.pc), warn(cpu.pc >= 90.0)));
            rows.push(match cpu.busiest_thread {
                Some(t) => line("busiest thread", format!("{t:.0}%"), warn(t >= 90.0)),
                None => line("busiest thread", "-", Tone::Dim),
            });
        }
        rows.push(line("RAM", format!("{:.1} GB", gb(full.ram)), Tone::Value));
        if let Some(v) = &full.vram {
            let used = gb(v.used);
            let usage = match v.target.map(gb) {
                // Both figures within four columns, even on cards over 99 GB.
                Some(target) => {
                    let precision = usize::from(used.max(target) < 99.95);
                    format!("used {used:.precision$}  target {target:.precision$} GB")
                }
                None => format!("used {used:.1} GB"),
            };
            rows.push(line("VRAM", usage, warn(v.used > v.budget)));
            rows.push(line("DXGI budget", format!("{:.1} GB", gb(v.budget)), Tone::Value));
            memory(&mut rows, v);
        }
        if let Some((used, budget)) = full.shared {
            rows.push(line("shared", format!("{:.1} / {:.1} GB", gb(used), gb(budget)), warn(used > budget)));
        }
        match &full.frame_warp {
            Some(FrameWarp::Active { input_age_ms, gpu_ms, degrees }) => {
                rows.push(line("input age", format!("{input_age_ms:.1} ms"), Tone::Value));
                rows.push(line("warp gpu", format!("{gpu_ms:.2} ms  {degrees:.1} deg"), Tone::Value));
            }
            Some(FrameWarp::Note { text, problem }) => {
                let text = crate::classic::cut(text, COLUMNS - 11);
                rows.push(line("frame warp", text, if *problem { Tone::Later } else { Tone::Dim }));
            }
            None => {}
        }
        rows.push(line("pipelines", count(full.pipelines.ready), Tone::Value));
        let Pipelines { making, queued, .. } = full.pipelines;
        if making + queued > 0 {
            rows.push(line("compiling", format!("{making} now, {queued} queued"), Tone::Later));
        }
        Panel::small(COLUMNS, rows)
    }

    pub fn size(&self) -> Size {
        self.panel().size()
    }

    pub fn draw(&self, theme: &Theme, scale: f32, opacity: u32) -> Picture {
        self.panel().draw(theme, scale, opacity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Pool, Rgb};

    fn texts(v: &PerfView) -> Vec<String> {
        v.panel().rows.iter().map(|r| r.spans.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join("|")).collect()
    }

    #[test]
    fn the_panel_has_the_rows_it_had() {
        let mut v = PerfView {
            clock: "2026-12-19 02:53:51".into(), fps: Some(22.0), frame_ms: Some(46.5), frames_ms: vec![46.5; 500],
            lows: Some(Lows { one_percent_ms: 111.0, tenth_percent_ms: 150.0, longest_ms: 160.0 }),
            ..Default::default()
        };
        assert_eq!(texts(&v), ["22|fps|46.5 ms", "Hora|2026-12-19 02:53:51", "1% low|  9 fps    111 ms"]);
        v.full = Some(Box::new(Full {
            gpu_percent: Some(98.0), copied_mb: Some(3.0),
            cpu: Some(Cpu { own: 40.0, pc: 92.0, busiest_thread: None }),
            ram: 6 << 30,
            vram: Some(Vram {
                used: 5 << 30, target: Some(5 << 30), budget: 4 << 30,
                pools: [("streamed textures", 2 << 30), ("geometry pieces", 300 << 20)]
                    .map(|(name, bytes)| Pool { name: name.into(), colour: Rgb::hex(0xf97316), bytes }).into(),
            }),
            pipelines: Pipelines { ready: 101_679, making: 8, queued: 40 },
            ..Default::default()
        }));
        assert_eq!(texts(&v)[2..], [
            "", "1% low|  9 fps    111 ms", "0.1% low|  7 fps    150 ms", "longest|  6 fps    160 ms",
            "GPU|98%  3 MB/frame", "CPU|40%  PC 92%", "busiest thread|-", "RAM|6.0 GB",
            "VRAM|used 5.0  target 5.0 GB", "DXGI budget|4.0 GB", "", "streamed textures|2.0 GB", "",
            "geometry pieces|300 MB", "", "pipelines|101,679", "compiling|8 now, 40 queued",
        ]);
        let Band::Bars(bars) = &v.panel().rows[2].band else { panic!() };
        assert_eq!(bars.len(), GRAPH);
        // Over the budget, and the PC busy: in the warning's colour.
        for at in [7, 10] {
            assert_eq!(v.panel().rows[at].spans[1].tone, Tone::Later, "{at}");
        }
    }

    #[test]
    fn extremes_are_drawn_at_the_size_they_say() {
        let long = "A very long name ".repeat(20);
        let v = PerfView {
            clock: long.clone(), fps: Some(f32::MAX), frame_ms: Some(f32::INFINITY),
            frame_generation: Some(FrameGeneration { backend: long.clone(), ratio: 4.0, fps: 9999.0 }),
            render: Some(([u32::MAX; 2], [u32::MAX; 2])),
            lows: Some(Lows { one_percent_ms: 0.0, tenth_percent_ms: f32::NAN, longest_ms: f32::MAX }),
            frames_ms: vec![5.0, f32::MAX, 500.0, f32::NAN, -1.0, f32::INFINITY],
            full: Some(Box::new(Full {
                gpu_percent: Some(f32::NAN), ram: u64::MAX,
                vram: Some(Vram { used: u64::MAX, target: Some(1), budget: 0, pools: vec![Pool { name: long.clone(), colour: Rgb::hex(0), bytes: u64::MAX }; 3] }),
                shared: Some((u64::MAX, 0)),
                frame_warp: Some(FrameWarp::Note { text: long, problem: true }),
                pipelines: Pipelines { ready: u64::MAX, making: 1, queued: 1 },
                ..Full::default()
            })),
        };
        for v in [v, PerfView::default()] {
            let (size, p) = (v.size(), v.draw(&Theme::EMBER, 0.75, 100));
            assert_eq!((p.width, p.height), ((size.width * 0.75).round() as u32, (size.height * 0.75).round() as u32));
        }
    }
}
