//! AURA: what the light, the exposure and the final pass were in each frame, put together by the
//! frame they were copied in, for the log and for a trace of the moments the picture jumps.
//!
//! The card's side is in `crate::ambient::exposure` (three copies a frame into a ring of read-back
//! slots, a mark of the frame written after each). Here, with no card: which slots are done
//! ([`Ring`]), when the picture jumps while the scene does not ([`Recorder`]), and a candidate for
//! the day and night of the street's light that only says what it would have done ([`DayNight`]).
//! Nothing here is read by a shader.
//!
//! `LARP_LIGHT_TRACE=<file>`: the moments are written there as lines of commas, and every frame is
//! copied; unset, the exposure is read five times a second for the log, as before.

use std::collections::VecDeque;
use std::io::Write;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Frames in flight. A slot is looked at from [`LAG`] frames on, and lost if it is not done when
/// its turn comes again.
pub(crate) const SLOTS: u32 = 16;
const LAG: u32 = 3;

/// The title's final passes (`PS_Composite*_97148495`), by hash, with the part of the name that
/// tells them apart; and the program that builds their local exposure's grid.
const FINAL: [(&str, &str); 12] = [
    ("7c649c422f6208e4", "plain"),
    ("6318f669e4f17d65", "NMB"),
    ("21da915f3071c7a5", "Noise"),
    ("5970ee6dbc47ec61", "NMBNoise"),
    ("bfd618d6a92d6fbd", "DM"),
    ("04162eaed327d750", "NMBDM"),
    ("0d516ef9c316e80e", "NoiseDM"),
    ("edc1d860ca8cdb6f", "NMBNoiseDM"),
    ("be9c4e3519c1360a", "MaskedLUTs"),
    ("31d25b75128c30a0", "NMBMaskedLUTs"),
    ("7e423c68e6346a24", "DMMaskedLUTs"),
    ("7a5b7c591df68abf", "NMBDMMaskedLUTs"),
];
const GRID: &str = "fd46520032208bed";

/// The final pass of `hash`, if it is one.
pub(crate) fn final_pass(hash: &str) -> Option<&'static str> {
    FINAL.iter().find(|f| f.0 == hash).map(|f| f.1)
}

/// Says which code a final pass or the grid runs, after the choice between a replacement and the
/// translation (`crate::pipeline`).
pub(crate) fn note_choice(hash: &str, container: &[u8], replaced: bool) {
    let Some(name) = final_pass(hash).or((hash == GRID).then_some("local exposure grid")) else { return };
    let (asked, found) = (crate::shader_cache::postfx_asked(), crate::shader_cache::postfx_strips(container));
    let said = |s: larp_shader::emit::Strips| format!("edges={} vignette={} local={}", s.gradient, s.vignette, s.local);
    tracing::info!(
        program = name,
        hash,
        runs = if replaced { "replacement" } else { "translation" },
        left_out_asked = said(asked),
        left_out = said(found),
        "final pass: the code in use"
    );
    // The grid and the pass must agree on the gradient: else the brightness looked up is not the one built.
    if asked.gradient && !found.gradient {
        tracing::warn!(program = name, "final pass: the dark edges are left in this program and not in the others");
    }
}

/// The options that change what is measured, as they were when the frame was recorded.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Config {
    pub(crate) indirect: &'static str,
    pub(crate) shade: &'static str,
    /// The least light of a room given to the shader, and whether the menu's.
    pub(crate) floor: f32,
    pub(crate) street_v11: bool,
    pub(crate) edges: bool,
    pub(crate) local: bool,
}

/// What the final pass was given and gave.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Pass {
    pub(crate) program: &'static str,
    /// `expScale`, and the five of the local exposure (on, under mid-grey, over it, detail, blend)
    /// from the title's own constants; NaN: not readable.
    pub(crate) scale: f32,
    pub(crate) local: [f32; 5],
}

/// A frame whose copies are under way.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pending {
    pub(crate) frame: u32,
    pub(crate) at: f32,
    pub(crate) config: Config,
    pub(crate) outdoors: Option<f32>,
    /// When the exposure's texel was asked for in this frame, and whether of half floats.
    pub(crate) exposure: Option<(f32, bool)>,
    /// The picture's copy: its format and the texels of each row.
    pub(crate) picture: Option<(i32, u32)>,
    pub(crate) pass: Option<Pass>,
}

/// The three copies of a slot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Piece {
    Light,
    Exposure,
    Picture,
}

/// A frame whose slot's time is up, and which of its copies arrived.
pub(crate) struct Done {
    pub(crate) of: Pending,
    pub(crate) light: bool,
    pub(crate) exposure: bool,
    pub(crate) picture: bool,
}

/// The slots, by frame.
#[derive(Default)]
pub(crate) struct Ring {
    slots: [Option<Pending>; SLOTS as usize],
    pub(crate) frame: u32,
    /// Copies asked for that never came in their slot's time.
    pub(crate) lost: u32,
}

impl Ring {
    /// The next frame's slot; before it, in `done`, the frames that are complete, oldest first,
    /// and those whose slot this one needs, complete or not. `mark` reads a slot's mark: the frame of the copy
    /// that is in it, written by the card once the copy is. Nothing waits.
    pub(crate) fn begin(&mut self, new: Pending, mark: impl Fn(u32, Piece) -> u32, mut done: impl FnMut(u32, Done)) -> u32 {
        self.frame = self.frame.wrapping_add(1).max(1);
        let now = self.frame;
        for age in (LAG..=SLOTS).rev() {
            let Some(frame) = now.checked_sub(age) else { continue };
            let slot = frame % SLOTS;
            let Some(p) = self.slots[slot as usize].filter(|p| p.frame == frame) else { continue };
            let there = |piece, asked: bool| asked && mark(slot, piece) == frame;
            let d = Done {
                of: p,
                light: there(Piece::Light, true),
                exposure: there(Piece::Exposure, p.exposure.is_some()),
                picture: there(Piece::Picture, p.picture.is_some()),
            };
            let owed = u32::from(!d.light) + u32::from(p.exposure.is_some() && !d.exposure) + u32::from(p.picture.is_some() && !d.picture);
            // (In order: a frame still under way holds back those after it.)
            if owed > 0 && age < SLOTS {
                break;
            }
            self.lost += owed;
            self.slots[slot as usize] = None;
            done(slot, d);
        }
        let slot = now % SLOTS;
        self.slots[slot as usize] = Some(Pending { frame: now, ..new });
        slot
    }

    /// The frame being recorded and its slot.
    pub(crate) fn current(&mut self) -> Option<(u32, &mut Pending)> {
        let slot = self.frame % SLOTS;
        self.slots[slot as usize].as_mut().map(|p| (slot, p))
    }
}

/// One frame, every number from the copy of that frame; NaN: not known.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sample {
    pub(crate) frame: u32,
    pub(crate) at: f32,
    pub(crate) config: Config,
    pub(crate) outdoors: f32,
    /// The exposure's EV, the one it goes to and its scale, and when its copy was asked for.
    pub(crate) ev: [f32; 4],
    /// `seen`, `middle`, `title_indirect`, `ours_added` (over the picture), `ours` in the far cells
    /// (the street's), the street's light, the sky's and its part of the picture.
    pub(crate) light: [f32; 8],
    /// The picture's dark fifth, its median and its bright twentieth, 0 to 1 as shown.
    pub(crate) picture: [f32; 3],
    pub(crate) pass: Pass,
}

/// Of `values`, the dark fifth's, the middle's and the bright twentieth's.
pub(crate) fn spread(values: &mut [f32]) -> [f32; 3] {
    if values.is_empty() {
        return [f32::NAN; 3];
    }
    values.sort_unstable_by(f32::total_cmp);
    [0.2, 0.5, 0.95].map(|part| values[((values.len() - 1) as f32 * part) as usize])
}

/// A shown level in EV, as a screen of gamma 2.2 gives it (an HDR picture's only roughly).
fn shown_ev(level: f32) -> f32 {
    // (Not `max`: it makes a number of one that is not known.)
    if level.is_nan() { level } else { (level.max(0.0).powf(2.2) + 5e-4).log2() }
}

/// The brightness of a texel of the final pass's target, 0 to 1 as stored; `None`: another format.
pub(crate) fn brightness(format: i32, b: &[u8]) -> Option<f32> {
    let word = || u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let [r, g, b] = match format {
        // R10G10B10A2; R8G8B8A8; B8G8R8A8; R16G16B16A16_FLOAT; R11G11B10_FLOAT
        23 | 24 => [0, 10, 20].map(|at| (word() >> at & 0x3ff) as f32 / 1023.0),
        27..=29 => [0, 8, 16].map(|at| (word() >> at & 0xff) as f32 / 255.0),
        87 | 90 | 91 => [16, 8, 0].map(|at| (word() >> at & 0xff) as f32 / 255.0),
        9 | 10 => [0, 2, 4].map(|at| crate::primitive::half_to_f32(u16::from_le_bytes([b[at], b[at + 1]]))),
        26 => {
            let small = |v: u32, bits: u32| {
                let (e, m) = (v >> bits, (v & ((1 << bits) - 1)) as f32 / (1 << bits) as f32);
                if e == 0 { m * (-14f32).exp2() } else { (1.0 + m) * (e as f32 - 15.0).exp2() }
            };
            let w = word();
            [small(w & 0x7ff, 6), small(w >> 11 & 0x7ff, 6), small(w >> 22, 5)]
        }
        _ => return None,
    };
    let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    luma.is_finite().then_some(luma)
}

/// The bytes of a texel of a format [`brightness`] reads.
pub(crate) fn texel_bytes(format: i32) -> Option<u32> {
    match format {
        9 | 10 => Some(8),
        23 | 24 | 26..=29 | 87 | 90 | 91 => Some(4),
        _ => None,
    }
}

/// Seconds kept before a moment and after it, the longest a level is followed, and the moments a
/// session writes.
const AROUND: f32 = 2.0;
const LONGEST: f32 = 15.0;
const MOST: u32 = 60;
/// A jump: the picture's dark part or its median by this many EV within a third of a second, while
/// the scene's own middle stays within [`STILL`].
const JUMP: f32 = 0.8;
const STILL: f32 = 0.5;

/// A moment to be written: its frames from 2 s before to 2 s after.
pub(crate) struct Moment {
    pub(crate) id: u32,
    pub(crate) cause: &'static str,
    pub(crate) began: f32,
    /// How long the level held; `None`: longer than it was followed.
    pub(crate) held: Option<f32>,
    /// Further jumps and marks in its time, which have no moment of their own.
    pub(crate) grouped: u32,
    pub(crate) lines: Vec<Sample>,
}

struct Open {
    moment: Moment,
    before: [f32; 2],
    returned: Option<f32>,
}

/// The frames of the last seconds, and the moment being followed.
#[derive(Default)]
pub(crate) struct Recorder {
    last: VecDeque<Sample>,
    open: Option<Open>,
    pub(crate) count: u32,
    /// Moments past [`MOST`], not written.
    pub(crate) suppressed: u32,
}

impl Recorder {
    /// The next frame; `marks`: presses of the marker's key since the last. A moment that is over is returned.
    pub(crate) fn next(&mut self, s: Sample, marks: u32) -> Option<Moment> {
        while self.last.front().is_some_and(|f| s.at - f.at > AROUND) {
            self.last.pop_front();
        }
        let shown = |s: &Sample| [shown_ev(s.picture[0]), shown_ev(s.picture[1])];
        let off = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs().max((a[1] - b[1]).abs());
        let now = shown(&s);
        let from = self
            .last
            .iter()
            .filter(|f| s.at - f.at <= 0.34)
            // (A picture or a scene not known is no jump: the comparisons with NaN are false.)
            .find(|f| off(shown(f), now) >= JUMP && ((f.light[1] + 2e-3) / (s.light[1] + 2e-3)).log2().abs() < STILL)
            .map(shown);
        self.last.push_back(s);
        if let Some(o) = &mut self.open {
            o.moment.lines.push(s);
            o.moment.grouped += marks;
            let gone = s.at - o.moment.began;
            // Over once the level it had is back for good; a mark's after six seconds.
            let back = if o.moment.cause == "mark" { gone >= 6.0 } else { gone > 0.4 && off(now, o.before) < JUMP / 2.0 };
            match o.returned {
                None if back => o.returned = Some(s.at),
                // (Gone from it again: the jump back to it is not one more.)
                Some(_) if from.is_some() && off(now, o.before) >= JUMP / 2.0 && o.moment.cause != "mark" => {
                    (o.returned, o.moment.grouped) = (None, o.moment.grouped + 1);
                }
                _ => {}
            }
            let over = o.returned.is_some_and(|at| s.at - at >= AROUND) || gone >= LONGEST + AROUND;
            return over.then(|| self.open.take()).flatten().map(|o| Moment {
                held: o.returned.map(|at| at - o.moment.began),
                ..o.moment
            });
        }
        let (cause, before) = match (marks > 0, from) {
            (true, _) => ("mark", now),
            (_, Some(before)) => ("picture", before),
            _ => return None,
        };
        self.count += 1;
        if self.count - self.suppressed > MOST {
            self.suppressed += 1;
            return None;
        }
        let moment = Moment { id: self.count, cause, began: s.at, held: None, grouped: marks.saturating_sub(1), lines: self.last.iter().copied().collect() };
        self.open = Some(Open { moment, before, returned: None });
        None
    }
}

/// The columns of [`line`].
pub(crate) const COLUMNS: &str = "event,cause,frame,t_s,from_event_s,exposure_now_ev,exposure_target_ev,exposure_scale,exposure_copy_t_s,\
seen,middle,title_indirect,ours_added_picture,ours_far_cells,street_now,sky,sky_part,outdoors,\
picture_dark,picture_median,picture_bright,final_pass,const_exposure_scale,local_on,local_below_grey,local_above_grey,local_detail,local_blend,\
indirect,shade,room_floor,street_rule,dark_edges,local_exposure";

fn line(m: &Moment, s: &Sample) -> String {
    // (What is not known is left empty, never 0.)
    let n = |v: f32| if v.is_finite() { format!("{v:.5}") } else { String::new() };
    let many = |v: &[f32]| v.iter().map(|v| n(*v)).collect::<Vec<_>>().join(",");
    format!(
        "{},{},{},{:.3},{:.3},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        m.id, m.cause, s.frame, s.at, s.at - m.began, many(&s.ev), many(&s.light), n(s.outdoors), many(&s.picture),
        s.pass.program, n(s.pass.scale), many(&s.pass.local),
        s.config.indirect, s.config.shade, n(s.config.floor),
        if s.config.street_v11 { "v11" } else { "new" },
        if s.config.edges { "on" } else { "off" },
        if s.config.local { "game" } else { "off" },
    )
}

/// Writes `m` to `file`, on a thread of its own.
pub(crate) fn write(file: std::path::PathBuf, m: Moment) {
    let written = std::thread::Builder::new().name("light trace".to_owned()).spawn(move || {
        let new = !file.exists();
        let text = m.lines.iter().map(|s| line(&m, s)).collect::<Vec<_>>().join("\n");
        let done = std::fs::OpenOptions::new().create(true).append(true).open(&file).and_then(|mut f| {
            if new {
                writeln!(f, "{COLUMNS}")?;
            }
            writeln!(f, "{text}")
        });
        if let Err(e) = done {
            tracing::warn!(error = %e, "light trace: not written");
        }
    });
    if let Err(e) = written {
        tracing::warn!(error = %e, "light trace: no thread to write it");
    }
}

/// Presses of the marker's key.
static MARKS: AtomicU32 = AtomicU32::new(0);

/// The marker: the F9 key, which shows or hides the performance panel too, so the press is seen in
/// a clip.
pub fn mark() {
    let n = MARKS.fetch_add(1, Relaxed) + 1;
    tracing::info!("light_mark #{n}");
}

pub(crate) fn marks() -> u32 {
    MARKS.load(Relaxed)
}

/// What the sky in view says of the hour.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Sky {
    /// None in view: says nothing.
    Absent,
    Dark,
    Bright,
    /// Some, but not drawn yet, or between the two.
    Unsure,
}

pub(crate) fn sky_of(luma: f32, part: f32, lit: f32) -> Sky {
    match (luma, part, lit) {
        (_, p, _) if p.is_nan() || p < 0.02 => Sky::Absent,
        (_, _, l) if l.is_nan() || l < 0.5 => Sky::Unsure,
        (l, ..) if l < 0.3 => Sky::Dark,
        (l, ..) if l > 1.0 => Sky::Bright,
        _ => Sky::Unsure,
    }
}

/// The exposure under which it is day and over which it is night, in EV; between them it says nothing.
/// (In the sessions of v12: -8 to -12.7 by day, rooms and shade too; -3.3 to +3.5 by night, and down to -7 for
/// moments before a lamp, under a sky that says night.)
const DAY: f32 = -4.0;
const NIGHT: f32 = -2.5;

/// A candidate for the hour of the street's light, beside the rule in `mean`: it is told the same
/// frames, changes nothing, and says what it would have done with each leap of that rule.
#[derive(Default)]
pub(crate) struct DayNight {
    /// The hour it holds to: day, night, or none yet.
    pub(crate) day: Option<bool>,
    /// Seconds that speak against it.
    against: f32,
    last: Option<f32>,
    roofed: f32,
    /// Seconds left in which less is asked: after a roof or a pause the hour may be another.
    review: f32,
    leaping: bool,
    /// Leaps it would have let, refused, and not known.
    pub(crate) counts: [u32; 3],
}

/// What it says of a leap.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Verdict {
    pub(crate) lets: Option<bool>,
    pub(crate) why: &'static str,
}

impl DayNight {
    /// A frame: the exposure of that frame alone (`None`: no copy of it arrived), and the way the
    /// rule in use is leaping (`Some(true)`: up).
    pub(crate) fn next(&mut self, at: f32, ev: Option<f32>, sky: Sky, outdoors: f32, leap: Option<bool>) -> Option<Verdict> {
        let gone = at - self.last.replace(at).unwrap_or(at);
        // A pause or a loading screen is no evidence; it only opens the question.
        if gone > 1.0 {
            (self.against, self.review) = (0.0, 6.0);
        }
        let dt = gone.clamp(0.0, 0.25);
        self.review = (self.review - dt).max(0.0);
        let (vote, why) = match (sky, ev) {
            (Sky::Dark, _) => (Some(false), "dark sky in view"),
            (Sky::Bright, _) => (Some(true), "bright sky in view"),
            (_, Some(ev)) if ev <= DAY => (Some(true), "a day's exposure, read this frame"),
            (_, Some(ev)) if ev >= NIGHT => (Some(false), "a night's exposure, read this frame"),
            (_, Some(_)) => (None, "an exposure between day and night"),
            (_, None) => (None, "no sky, and no exposure of this frame"),
        };
        // Under a roof neither is the street's: only its time counts.
        if outdoors < 0.25 {
            self.roofed += dt;
            self.against = 0.0;
        } else if outdoors >= 0.5 {
            if std::mem::take(&mut self.roofed) >= 5.0 {
                self.review = 6.0;
            }
            match vote {
                Some(v) if self.day != Some(v) => self.against += dt,
                _ => self.against = (self.against - 2.0 * dt).max(0.0),
            }
            if self.against >= if self.day.is_none() || self.review > 0.0 { 0.5 } else { 2.0 } {
                tracing::info!(why, "day_night (not in use): {}", if vote == Some(true) { "day" } else { "night" });
                (self.day, self.against) = (vote, 0.0);
            }
        }
        let began = leap.filter(|_| !self.leaping);
        self.leaping = leap.is_some();
        let up = began?;
        let (hour, why) = if vote.is_some() { (vote, why) } else { (self.day, if self.day.is_some() { "the hour held to" } else { why }) };
        let lets = hour.map(|day| day == up);
        self.counts[match lets { Some(true) => 0, Some(false) => 1, None => 2 }] += 1;
        Some(Verdict { lets, why })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pending(at: f32, config: Config) -> Pending {
        Pending { frame: 0, at, config, outdoors: Some(1.0), exposure: None, picture: None, pass: None }
    }

    /// Frames with an exposure asked for in one of six, one copy lost, one late by more than the slots, the
    /// options changed under way and a pause of 3.9 s: each copy is told with its own frame, options and time.
    #[test]
    fn a_frames_numbers_are_its_own() {
        let options = [Config { indirect: "stabilized", ..Config::default() }, Config { indirect: "off", ..Config::default() }];
        let mut ring = Ring::default();
        // What the card has written in each slot: the light's mark, the exposure's, and when it will.
        let mut card: Vec<[(u32, u32); 3]> = vec![[(0, 0); 3]; SLOTS as usize];
        let mut got = Vec::new();
        for n in 1..=200u32 {
            let at = n as f32 / 30.0 + if n > 120 { 3.9 } else { 0.0 };
            let config = options[usize::from(n >= 60)];
            let slot = ring.begin(
                pending(at, config),
                |slot, piece| { let (mark, when) = card[slot as usize][piece as usize]; if when <= n { mark } else { 0 } },
                |_, d| got.push((d.of, d.light, d.exposure)),
            );
            if n.is_multiple_of(6) {
                ring.current().unwrap().1.exposure = Some((at, false));
            }
            // The card is two frames behind; the light of 42 never comes, the exposure of 90 comes 20 frames late.
            card[slot as usize][0] = (if n == 42 { 0 } else { n }, n + 2);
            card[slot as usize][1] = (n, n + if n == 90 { 20 } else { 2 });
        }
        assert_eq!(ring.lost, 2);
        // Every frame once, in order, but for those still under way.
        assert!(got.iter().enumerate().all(|(i, g)| g.0.frame == i as u32 + 1), "{}", got.len());
        assert!(got.len() >= 190);
        for (p, light, exposure) in got {
            assert_eq!(light, p.frame != 42);
            assert_eq!(exposure, p.frame.is_multiple_of(6) && p.frame != 90, "{p:?}");
            assert_eq!(p.config, options[usize::from(p.frame >= 60)]);
            assert_eq!(p.at, p.frame as f32 / 30.0 + if p.frame > 120 { 3.9 } else { 0.0 });
        }
    }

    fn sample(at: f32, picture: f32, middle: f32) -> Sample {
        let mut light = [0.01; 8];
        light[1] = middle;
        Sample { frame: (at * 30.0) as u32, at, config: Config::default(), outdoors: 0.0, ev: [f32::NAN; 4], light, picture: [picture; 3], pass: Pass::default() }
    }

    /// A lamp in view from 5 s to 11.8 s lifts the picture and not the scene: one moment, whole.
    #[test]
    fn a_level_that_holds_is_kept_whole() {
        for rate in [16.0, 30.0, 144.0] {
            let mut r = Recorder::default();
            let mut told = Vec::new();
            for n in 0..(20.0 * rate) as u32 {
                let at = n as f32 / rate;
                // (One picture in fifty does not come.)
                let picture = if n % 50 == 7 { f32::NAN } else if (5.0..11.8).contains(&at) { 0.2 } else { 0.08 };
                told.extend(r.next(sample(at, picture, 0.002), 0));
            }
            assert_eq!(told.len(), 1);
            let m = &told[0];
            assert!((m.held.unwrap() - 6.8).abs() < 0.2 && m.cause == "picture", "{:?}", m.held);
            assert!(m.lines[0].at < 3.1 && m.lines.last().unwrap().at > 13.7);
            assert!(m.lines.windows(2).all(|w| w[1].at > w[0].at), "no frame twice");
        }
    }

    #[test]
    fn another_scene_is_no_jump_and_a_mark_is_one() {
        let mut r = Recorder::default();
        let told = |r: &mut Recorder, marked: bool| (0..400).filter_map(|n| {
            let at = n as f32 / 30.0;
            let lit = n >= 100;
            // The camera turned to a brighter place; or no picture read at all.
            let s = if marked { sample(at, f32::NAN, 0.002) } else { sample(at, if lit { 0.4 } else { 0.08 }, if lit { 0.1 } else { 0.002 }) };
            r.next(s, u32::from(marked && n == 100))
        }).collect::<Vec<_>>();
        assert!(told(&mut r, false).is_empty() && r.count == 0);
        let mut r = Recorder::default();
        let moments = told(&mut r, true);
        assert_eq!((moments.len(), moments[0].cause), (1, "mark"));
        // What was not read is left empty, and each line has every column.
        let text = line(&moments[0], &moments[0].lines[0]);
        assert_eq!(text.split(',').count(), COLUMNS.split(',').count(), "{text}");
        assert!(text.contains(",,"));
    }

    #[test]
    fn texels_are_read_by_their_format() {
        for (format, b) in [(24, &0xffff_ffffu32.to_le_bytes()[..]), (28, &[255; 4]), (87, &[255; 4]), (10, &[0, 0x3c, 0, 0x3c, 0, 0x3c, 0, 0]), (26, &(0x3c0u32 | 0x3c0 << 11 | 0x1e0 << 22).to_le_bytes())] {
            assert!((brightness(format, b).unwrap() - 1.0).abs() < 1e-4, "{format}");
            assert_eq!(texel_bytes(format), Some(b.len() as u32));
        }
        assert_eq!((brightness(41, &[0; 4]), texel_bytes(41)), (None, None));
    }

    /// Frames of one kind for some seconds, at `rate` a second.
    fn run(d: &mut DayNight, at: &mut f32, seconds: f32, rate: f32, ev: Option<f32>, sky: Sky, outdoors: f32) {
        for _ in 0..(seconds * rate) as u32 {
            *at += 1.0 / rate;
            assert_eq!(d.next(*at, ev, sky, outdoors, None), None);
        }
    }

    /// The two of the prompt that look the same: fifteen seconds under a roof by day, then a dark wall.
    #[test]
    fn a_wall_in_the_shade_is_no_night_and_a_night_without_a_sky_is_one() {
        for rate in [16.0, 30.0, 60.0, 144.0] {
            for night in [false, true] {
                let (mut d, mut at) = (DayNight::default(), 0.0);
                run(&mut d, &mut at, 3.0, rate, Some(-12.0), Sky::Bright, 1.0);
                run(&mut d, &mut at, 16.0, rate, Some(-8.3), Sky::Absent, 0.0);
                // Out: half a second in which the copies are still a day's, or none arrives.
                run(&mut d, &mut at, 0.3, rate, None, Sky::Absent, 1.0);
                run(&mut d, &mut at, 0.7, rate, Some(if night { -1.0 } else { -9.0 }), Sky::Absent, 1.0);
                assert_eq!(d.day, Some(!night), "{rate}");
                let said = d.next(at + 1.0 / rate, None, Sky::Absent, 1.0, Some(false)).unwrap();
                assert_eq!(said, Verdict { lets: Some(night), why: "the hour held to" });
            }
        }
    }

    #[test]
    fn a_lamp_at_night_is_no_day_and_a_bed_is() {
        let (mut d, mut at) = (DayNight::default(), 0.0);
        run(&mut d, &mut at, 2.0, 30.0, Some(-1.0), Sky::Dark, 1.0);
        // Headlights in the face, with the night's sky in view, and for a second without it.
        run(&mut d, &mut at, 10.0, 30.0, Some(-7.0), Sky::Dark, 1.0);
        run(&mut d, &mut at, 1.0, 30.0, Some(-7.0), Sky::Absent, 1.0);
        assert_eq!(d.day, Some(false));
        // Slept till morning: the pause itself says nothing, the day does within a second.
        at += 3.9;
        run(&mut d, &mut at, 0.1, 30.0, None, Sky::Unsure, 1.0);
        assert_eq!(d.day, Some(false));
        run(&mut d, &mut at, 0.7, 30.0, Some(-12.0), Sky::Unsure, 1.0);
        assert_eq!(d.day, Some(true));
        // And what nobody knows it does not say.
        let said = DayNight::default().next(1.0, Some(-3.0), Sky::Absent, 1.0, Some(true)).unwrap();
        assert_eq!(said.lets, None);
    }

    /// A log of a session, one line a second, told to the candidate: `LIGHT_LOG=<play.log>`. (A line a
    /// second is less than it gets in the game: it needs twice to four times as long.)
    #[test]
    #[ignore = "requires LIGHT_LOG, a session's log"]
    fn a_session_told_again() {
        let text = std::fs::read_to_string(std::env::var("LIGHT_LOG").unwrap()).unwrap();
        let number = |l: &str, name: &str| {
            let rest = &l[l.find(name)? + name.len()..];
            rest[..rest.find(|c: char| !"+-.0123456789".contains(c)).unwrap_or(rest.len())].parse::<f32>().ok()
        };
        let (mut d, mut hours, mut at, mut was) = (DayNight::default(), None, 0.0, None);
        for l in text.lines().filter(|l| l.contains("exposure: ") && l.contains("goes_to=")) {
            let (Some(luma), Some(part), Some(lit)) = (number(l, "| sky="), number(l, " of="), number(l, " lit=")) else { continue };
            at += 0.99;
            let ev = number(l, "exp_curr=").filter(|_| !l.contains("(old)"));
            let (count, up) = (number(l, "hours="), number(l, "off=").is_some_and(|o| o > 0.0));
            let leap = (hours.is_some() && count != hours).then_some(up);
            hours = count;
            let said = d.next(at, ev, sky_of(luma, part / 100.0, lit / 100.0), number(l, "outdoors=").unwrap_or(-1.0), leap);
            if said.is_some() || d.day != was {
                println!("{} day={:?} ev={ev:?} street={:?} {said:?}", l.get(..19).unwrap_or(""), d.day, number(l, " now="));
            }
            was = d.day;
        }
        println!("lets, refuses, does not know: {:?}", d.counts);
    }
}
