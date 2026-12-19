//! AURA: what the light, the exposure and the final pass were in each frame, put together by the
//! frame they were copied in, for the log and for a trace of the moments the picture jumps.
//!
//! The card's side is in `crate::ambient::exposure` (four copies a frame into a ring of read-back
//! slots, a mark of the frame written after each). Here, with no card: which slots are done
//! ([`Ring`]), when the picture jumps while the scene does not ([`Recorder`]), and a candidate for
//! the day and night of the street's light that only says what it would have done ([`DayNight`]).
//! Nothing here is read by a shader.
//!
//! `LARP_LIGHT_TRACE=<file>`: the moments are written there as lines of commas, and every frame is
//! copied; unset, the exposure is read five times a second for the log, as before.

use std::collections::VecDeque;
use std::io::Write;
use std::sync::{Mutex, OnceLock};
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

/// The code each of them runs and what is left out of it, as it was last chosen.
static RUNS: Mutex<Vec<(&str, &str, String)>> = Mutex::new(Vec::new());

/// Says which code a final pass or the grid runs, after the choice between a replacement and the
/// translation (`crate::pipeline`).
pub(crate) fn note_choice(hash: &str, container: &[u8], replaced: bool) {
    let Some(name) = final_pass(hash).or((hash == GRID).then_some("local exposure grid")) else { return };
    let (asked, found) = (crate::shader_cache::postfx_asked(), crate::shader_cache::postfx_strips(container));
    let said = |s: larp_shader::emit::Strips| format!("edges={} vignette={} local={}", s.gradient, s.vignette, s.local);
    let runs = if replaced { "replacement" } else { "translation" };
    let left = [(found.gradient, "edges"), (found.vignette, "vignette"), (found.local, "local")].iter().filter(|f| f.0).map(|f| f.1).collect::<Vec<_>>().join("+");
    let mut ran = RUNS.lock().unwrap_or_else(|e| e.into_inner());
    ran.retain(|r| r.0 != name);
    ran.push((name, runs, if left.is_empty() { "none".to_owned() } else { left }));
    drop(ran);
    tracing::info!(
        program = name,
        hash,
        runs,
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
    /// `Room light units`: new asked for, else v13's.
    pub(crate) new_units: bool,
    pub(crate) street_v11: bool,
    pub(crate) edges: bool,
    pub(crate) local: bool,
}

/// What the final pass was given and gave.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Pass {
    pub(crate) program: &'static str,
    /// The five of the local exposure (on, under mid-grey, over it, detail, blend) from the title's own
    /// constants; NaN: not readable. (The first is an integer's bits.)
    pub(crate) local: [f32; 5],
}

/// A frame whose copies are under way.
#[derive(Clone, Copy, Debug, Default)]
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
    /// Whether what `raise` and the final pass read was copied after the final pass; if not the latter's, why;
    /// and whether both read it at the same place of the title's memory.
    pub(crate) final_asked: bool,
    pub(crate) final_why: &'static str,
    pub(crate) final_same: Option<bool>,
    /// The pre-exposure the title gave an upscaler before this frame, as it came (NaN: it called none).
    pub(crate) upscaler: f32,
}

/// The four copies of a slot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Piece {
    Light,
    Exposure,
    Picture,
    Final,
}

/// A frame whose slot's time is up, and which of its copies arrived.
pub(crate) struct Done {
    pub(crate) of: Pending,
    pub(crate) light: bool,
    pub(crate) exposure: bool,
    pub(crate) picture: bool,
    pub(crate) last: bool,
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
                last: there(Piece::Final, p.final_asked),
            };
            let owed = [!d.light, p.exposure.is_some() && !d.exposure, p.picture.is_some() && !d.picture, p.final_asked && !d.last]
                .into_iter()
                .map(u32::from)
                .sum::<u32>();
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

/// The pre-exposure of a frame, as `raise` read it, as the final pass did, and what was made of it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Units {
    /// What `raise` was asked; `None`: none ran in the frame, or no copy of it came.
    pub(crate) asked: Option<crate::ambient::units::Asked>,
    /// One over the pre-exposure and the pre-exposure, the least light used and what the shader said of them.
    pub(crate) read: [f32; 4],
    pub(crate) factor: f32,
    /// The same two as the final pass was given them, and why not.
    pub(crate) last: [f32; 2],
    pub(crate) last_why: &'static str,
    pub(crate) same: Option<bool>,
    pub(crate) upscaler: f32,
}

impl Units {
    pub(crate) const NONE: Self =
        Self { asked: None, read: [f32::NAN; 4], factor: f32::NAN, last: [f32::NAN; 2], last_why: "no copy", same: None, upscaler: f32::NAN };

    /// Of the three rows copied after the final pass of `p`; `noted`: the number of the `raise` of the frame
    /// before, whose numbers stay in the cells when none runs.
    pub(crate) fn of(p: &Pending, rows: Option<[[f32; 4]; 3]>, noted: &mut Option<f32>) -> Self {
        let none = Self { upscaler: p.upscaler, last_why: if p.final_why.is_empty() { "no copy" } else { p.final_why }, ..Self::NONE };
        let Some([read, [serial, factor, ..], [inverse, pre, ..]]) = rows else { return none };
        let mut said = if p.final_why.is_empty() { Self { last: [inverse, pre], last_why: "", same: p.final_same, ..none } } else { none };
        if noted.replace(serial) != Some(serial)
            && let Some(asked) = crate::ambient::units::asked(serial)
        {
            (said.asked, said.read, said.factor) = (Some(asked), read, factor);
        }
        said
    }

    /// Whether `raise` read the pre-exposure in order.
    pub(crate) fn good(&self) -> bool {
        self.asked.is_some() && matches!(self.read[3], 1.0 | 4.0)
    }

    /// Whether the final pass's scale came, and is one.
    pub(crate) fn scaled(&self) -> bool {
        self.last[0].is_finite() && self.last[0] > 0.0
    }

    /// The unit the least light was in, and why it is v13's.
    pub(crate) fn used(&self) -> (&'static str, &'static str) {
        let Some(asked) = self.asked else { return ("", "no pass of ours in this frame") };
        let read = match self.read[3] {
            0.0 => "the buffer is not there",
            1.0 => "",
            2.0 => "no number over zero",
            3.0 => "the two numbers are not each other's inverse",
            4.0 => "the factor is out of bounds",
            _ => "not known",
        };
        match asked.state {
            "new" if read.is_empty() => ("new", ""),
            "new" | "v13" | "not in a room" if !read.is_empty() => ("v13", read),
            "v13" => ("v13", "asked for"),
            why => ("v13", why),
        }
    }

    /// For the line a second.
    pub(crate) fn said(&self) -> String {
        let (used, why) = self.used();
        let Some(a) = self.asked else { return why.to_owned() };
        format!(
            "{used}{} P={:?} S={:?} q={:?} P_ref={:?} floor={:?}->{:?}",
            if why.is_empty() { String::new() } else { format!(" ({why})") },
            self.read[1], self.last[0], self.factor, a.reference, a.lowest, self.read[2]
        )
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
    pub(crate) units: Units,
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
/// session writes; the marker's have their own number, so that jumps cannot use it up.
const AROUND: f32 = 2.0;
const LONGEST: f32 = 15.0;
const MOST: u32 = 60;
const MOST_MARKED: u32 = 40;
/// Seconds from a mark that are written whatever the picture does.
const MARKED: f32 = 6.0;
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
    /// Its frames; of a mark's, those since the last part of it ([`Recorder::next`]).
    pub(crate) lines: Vec<Sample>,
    /// The whole of it, with its last part.
    pub(crate) end: Option<End>,
}

/// What a moment came to: its first and last frame, those written, and of them those with the
/// pre-exposure `raise` read in order and with the final pass's scale.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct End {
    pub(crate) first: u32,
    pub(crate) last: u32,
    pub(crate) written: u32,
    pub(crate) read: u32,
    pub(crate) scaled: u32,
}

impl End {
    fn add(&mut self, s: &Sample) {
        if self.written == 0 {
            self.first = s.frame;
        }
        self.last = s.frame;
        self.written += 1;
        self.read += u32::from(s.units.good());
        self.scaled += u32::from(s.units.scaled());
    }
}

struct Open {
    moment: Moment,
    before: [f32; 2],
    returned: Option<f32>,
}

/// A mark's moment under way.
struct Marked {
    moment: Moment,
    so_far: End,
    sent: f32,
}

/// The frames of the last seconds, and the moment being followed.
#[derive(Default)]
pub(crate) struct Recorder {
    last: VecDeque<Sample>,
    open: Option<Open>,
    marked: Option<Marked>,
    marks: u32,
    jumps: u32,
    pub(crate) count: u32,
    /// Moments past [`MOST`] and [`MOST_MARKED`], not written.
    pub(crate) suppressed: u32,
}

impl Recorder {
    /// The next frame; `marks`: presses of the marker's key since the last. Returned: a jump's moment that is
    /// over, and each second the part of a mark's that is new, so that closing the game loses a second at most.
    /// A mark's is written whatever the picture does and however many jumps there were; a press in it is
    /// the same test, not another.
    pub(crate) fn next(&mut self, s: Sample, marks: u32) -> Vec<Moment> {
        let mut told: Vec<Moment> = self.jump(s).into_iter().collect();
        if let Some(m) = &mut self.marked {
            m.moment.grouped += marks;
            m.moment.lines.push(s);
            m.so_far.add(&s);
        } else if marks > 0 {
            self.marks += 1;
            if self.marks > MOST_MARKED {
                self.suppressed += 1;
                return told;
            }
            self.count += 1;
            let lines: Vec<Sample> = self.last.iter().copied().collect();
            let mut so_far = End::default();
            lines.iter().for_each(|l| so_far.add(l));
            let moment = Moment { id: self.count, cause: "mark", began: s.at, held: Some(MARKED), grouped: marks - 1, lines, end: None };
            self.marked = Some(Marked { moment, so_far, sent: f32::NEG_INFINITY });
        }
        if let Some(m) = &mut self.marked {
            let over = s.at - m.moment.began >= MARKED + AROUND;
            if over || s.at - m.sent >= 1.0 {
                m.sent = s.at;
                let lines = std::mem::take(&mut m.moment.lines);
                told.push(Moment { lines, end: over.then_some(m.so_far), ..m.moment });
            }
            if over {
                self.marked = None;
            }
        }
        told
    }

    /// The jump's moment that is over with this frame.
    fn jump(&mut self, s: Sample) -> Option<Moment> {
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
            let gone = s.at - o.moment.began;
            // Over once the level it had is back for good.
            let back = gone > 0.4 && off(now, o.before) < JUMP / 2.0;
            match o.returned {
                None if back => o.returned = Some(s.at),
                // (Gone from it again: the jump back to it is not one more.)
                Some(_) if from.is_some() && off(now, o.before) >= JUMP / 2.0 => {
                    (o.returned, o.moment.grouped) = (None, o.moment.grouped + 1);
                }
                _ => {}
            }
            let over = o.returned.is_some_and(|at| s.at - at >= AROUND) || gone >= LONGEST + AROUND;
            return over.then(|| self.open.take()).flatten().map(|o| {
                let mut end = End::default();
                o.moment.lines.iter().for_each(|l| end.add(l));
                Moment { held: o.returned.map(|at| at - o.moment.began), end: Some(end), ..o.moment }
            });
        }
        let before = from?;
        if self.jumps >= MOST {
            self.suppressed += 1;
            return None;
        }
        (self.count, self.jumps) = (self.count + 1, self.jumps + 1);
        let moment = Moment { id: self.count, cause: "picture", began: s.at, held: None, grouped: 0, lines: self.last.iter().copied().collect(), end: None };
        self.open = Some(Open { moment, before, returned: None });
        None
    }
}

/// The pre-exposure of a place marked: the middle of the logarithms of `frames` frames, those of each
/// of its windows, and by how many EV nine tenths of the frames lie apart.
#[derive(Debug)]
pub(crate) struct Found {
    pub(crate) p: f32,
    pub(crate) windows: Vec<f32>,
    pub(crate) spread: f32,
    pub(crate) frames: usize,
    /// The session's first: the one to use.
    pub(crate) first: bool,
}

/// Looks for the reference of `Room light units` in the six seconds after a mark: three windows of two seconds
/// in a room, with v13's light, in which the pre-exposure hardly moves.
#[derive(Default)]
pub(crate) struct Reference {
    began: Option<f32>,
    seen: Vec<(f32, f32)>,
    had: bool,
}

impl Reference {
    pub(crate) fn next(&mut self, s: &Sample, marks: u32) -> Option<Result<Found, &'static str>> {
        if marks > 0 && self.began.is_none() {
            (self.began, self.seen) = (Some(s.at), Vec::new());
        }
        let began = self.began?;
        let give_up = |me: &mut Self, why| {
            me.began = None;
            Some(Err(why))
        };
        if s.config.new_units {
            return give_up(self, "new is in use: the reference is taken with v13");
        }
        if s.config.indirect != "stabilized" {
            return give_up(self, "indirect light is not stabilized");
        }
        if !(0.0..0.25).contains(&s.outdoors) {
            return give_up(self, "not in a room");
        }
        if s.units.good() {
            self.seen.push((s.at - began, s.units.read[1].log2()));
        }
        if s.at - began < MARKED {
            return None;
        }
        self.began = None;
        let middle = |mut v: Vec<f32>| {
            v.sort_unstable_by(f32::total_cmp);
            (v.len() >= 10).then(|| v[v.len() / 2])
        };
        let window = |n: usize| middle(self.seen.iter().filter(|v| (v.0 / 2.0) as usize == n).map(|v| v.1).collect());
        let (Some(a), Some(b), Some(c)) = (window(0), window(1), window(2)) else {
            return Some(Err("too few frames with the pre-exposure read"));
        };
        let mut all: Vec<f32> = self.seen.iter().map(|v| v.1).collect();
        all.sort_unstable_by(f32::total_cmp);
        let at = |part: f32| all[((all.len() - 1) as f32 * part) as usize];
        let spread = at(0.95) - at(0.05);
        if spread > 0.5 {
            return Some(Err("the pre-exposure moved by more than half an EV: mark a moment in which the picture is still"));
        }
        let first = !std::mem::replace(&mut self.had, true);
        Some(Ok(Found { p: at(0.5).exp2(), windows: [a, b, c].map(f32::exp2).to_vec(), spread, frames: all.len(), first }))
    }
}

/// How many frames had what, said after the first [`Cover::SOON`] with a pass of ours and then each [`Cover::OFTEN`].
#[derive(Default)]
pub(crate) struct Cover {
    frames: u32,
    read: u32,
    scaled: u32,
    agree: u32,
    used: u32,
    whys: std::collections::BTreeMap<&'static str, u32>,
}

impl Cover {
    const SOON: u32 = 300;
    const OFTEN: u32 = 9000;

    pub(crate) fn next(&mut self, s: &Sample) -> Option<String> {
        let u = &s.units;
        let (used, why) = u.used();
        if !why.is_empty() {
            *self.whys.entry(why).or_default() += 1;
        }
        if !u.scaled() && !u.last_why.is_empty() {
            *self.whys.entry(u.last_why).or_default() += 1;
        }
        // (A screen without our pass says nothing of the reading.)
        u.asked?;
        self.frames += 1;
        self.read += u32::from(u.good());
        self.scaled += u32::from(u.scaled());
        self.agree += u32::from(u.good() && (u.read[0] / u.last[0] - 1.0).abs() < 1e-3);
        self.used += u32::from(used == "new");
        if self.frames != Self::SOON && !self.frames.is_multiple_of(Self::OFTEN) {
            return None;
        }
        let whys = self.whys.iter().map(|(why, n)| format!("{why}: {n}")).collect::<Vec<_>>().join("; ");
        Some(format!(
            "of {} frames the pre-exposure was read in {}, the final pass's scale in {}, the same in {}; new in use in {}{} | {whys}",
            self.frames, self.read, self.scaled, self.agree, self.used,
            if self.read == 0 { "; NO SCALE VALIDATED: the light stays v13's" } else { "" }
        ))
    }
}

/// The form of the file, and the session: the seconds since 1970 at which it began.
const SCHEMA: &str = "14";
fn session() -> u64 {
    static BEGAN: OnceLock<u64> = OnceLock::new();
    *BEGAN.get_or_init(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()))
}

/// The columns of [`line`]. (v13's come first, in their order.)
pub(crate) const COLUMNS: &str = "event,cause,frame,t_s,from_event_s,exposure_now_ev,exposure_target_ev,exposure_scale,exposure_copy_t_s,\
seen,middle,title_indirect,ours_added_picture,ours_far_cells,street_now,sky,sky_part,outdoors,\
picture_dark,picture_median,picture_bright,final_pass,const_exposure_scale,local_on,local_below_grey,local_above_grey,local_detail,local_blend,\
indirect,shade,room_floor,street_rule,dark_edges,local_exposure,\
schema,session,p_read,p_read_bits,p_inverse,final_scale,final_scale_bits,final_p,p_gap_ev,same_buffer,upscaler_p,p_ref,q,\
floor_v13,floor_inside,floor_sent,known,units_asked,units_used,units_why,scale_why,runs,left_out,local_on_bits,raise_serial";

fn line(m: &Moment, s: &Sample) -> String {
    // (What is not known is left empty, never 0.)
    let n = |v: f32| if v.is_finite() { format!("{v:.5}") } else { String::new() };
    let many = |v: &[f32]| v.iter().map(|v| n(*v)).collect::<Vec<_>>().join(",");
    // (Shortest text that reads back as the same number; what is no number is kept as it is.)
    let whole = |v: f32| format!("{v:?}");
    let (u, a) = (&s.units, s.units.asked);
    let of = |there: bool, v: f32| if there { whole(v) } else { String::new() };
    let bits = |there: bool, v: f32| if there { format!("{:#010x}", v.to_bits()) } else { String::new() };
    let (read, last) = (a.is_some() && u.read[3] != 0.0, u.last_why.is_empty());
    let (used, why) = u.used();
    let ran = RUNS.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|r| r.0 == s.pass.program).cloned();
    let units = [
        SCHEMA.to_owned(),
        session().to_string(),
        of(read, u.read[1]),
        bits(read, u.read[1]),
        of(read, u.read[0]),
        of(last, u.last[0]),
        bits(last, u.last[0]),
        of(last, u.last[1]),
        of(u.good() && u.scaled(), (u.read[1] * u.last[0]).log2()),
        u.same.map_or(String::new(), |same| if same { "yes" } else { "no" }.to_owned()),
        of(!u.upscaler.is_nan(), u.upscaler),
        a.filter(|a| a.reference > 0.0).map_or(String::new(), |a| whole(a.reference)),
        of(used == "new", u.factor),
        a.map_or(String::new(), |a| whole(a.lowest)),
        a.map_or(String::new(), |a| whole(a.inside)),
        of(a.is_some(), u.read[2]),
        a.map_or(String::new(), |a| whole(a.known)),
        if s.config.new_units { "new" } else { "v13" }.to_owned(),
        used.to_owned(),
        why.to_owned(),
        u.last_why.to_owned(),
        ran.as_ref().map_or(String::new(), |r| r.1.to_owned()),
        ran.map_or(String::new(), |r| r.2),
        bits(!s.pass.local[0].is_nan(), s.pass.local[0]),
        a.map_or(String::new(), |a| a.serial.to_string()),
    ]
    .join(",");
    format!(
        "{},{},{},{:.3},{:.3},{},{},{},{},{},{},{},{},{},{},{},{},{},{units}",
        m.id, m.cause, s.frame, s.at, s.at - m.began, many(&s.ev), many(&s.light), n(s.outdoors), many(&s.picture),
        s.pass.program, of(last, u.last[0]), many(&s.pass.local),
        s.config.indirect, s.config.shade, n(s.config.floor),
        if s.config.street_v11 { "v11" } else { "new" },
        if s.config.edges { "on" } else { "off" },
        if s.config.local { "game" } else { "off" },
    )
}

/// Adds the frames of `m` to `file`.
fn append(file: &std::path::Path, m: &Moment) -> std::io::Result<()> {
    let new = !file.exists();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(file)?;
    if new {
        writeln!(f, "{COLUMNS}")?;
    }
    let text: String = m.lines.iter().map(|s| line(m, s) + "\n").collect();
    f.write_all(text.as_bytes())
}

/// Writes `m` to `file`, on a thread of its own, one after the other.
pub(crate) fn write(file: &'static std::path::Path, m: Moment) {
    static TO: OnceLock<std::sync::mpsc::Sender<Moment>> = OnceLock::new();
    let to = TO.get_or_init(|| {
        let (to, from) = std::sync::mpsc::channel::<Moment>();
        let began = std::thread::Builder::new().name("light trace".to_owned()).spawn(move || {
            for m in from {
                if let Err(e) = append(file, &m) {
                    tracing::warn!(error = %e, "light trace: not written");
                }
            }
        });
        if let Err(e) = began {
            tracing::warn!(error = %e, "light trace: no thread to write it");
        }
        to
    });
    let _ = to.send(m);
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
        Pending { at, config, outdoors: Some(1.0), ..Pending::default() }
    }

    /// Frames with an exposure asked for in one of six, one copy lost, one late by more than the slots, the
    /// options changed under way and a pause of 3.9 s: each copy is told with its own frame, options and time.
    #[test]
    fn a_frames_numbers_are_its_own() {
        let options = [Config { indirect: "stabilized", ..Config::default() }, Config { indirect: "off", ..Config::default() }];
        let mut ring = Ring::default();
        // What the card has written in each slot: the light's mark, the exposure's, and when it will.
        let mut card: Vec<[(u32, u32); 4]> = vec![[(0, 0); 4]; SLOTS as usize];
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
        Sample { frame: (at * 30.0) as u32, at, config: Config::default(), outdoors: 0.0, ev: [f32::NAN; 4], light, picture: [picture; 3], pass: Pass::default(), units: Units::NONE }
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
        let told = |r: &mut Recorder, marked: bool| (0..400).flat_map(|n| {
            let at = n as f32 / 30.0;
            let lit = n >= 100;
            // The camera turned to a brighter place; or no picture read at all.
            let s = if marked { sample(at, f32::NAN, 0.002) } else { sample(at, if lit { 0.4 } else { 0.08 }, if lit { 0.1 } else { 0.002 }) };
            r.next(s, u32::from(marked && n == 100))
        }).collect::<Vec<_>>();
        assert!(told(&mut r, false).is_empty() && r.count == 0);
        let mut r = Recorder::default();
        let moments = told(&mut r, true);
        assert!(moments.iter().all(|m| m.cause == "mark" && m.id == 1) && moments.len() > 6);
        assert!(moments.iter().rev().skip(1).all(|m| m.end.is_none()) && moments.last().unwrap().end.is_some());
        // What was not read is left empty, and each line has every column.
        let text = line(&moments[0], &moments[0].lines[0]);
        assert_eq!(text.split(',').count(), COLUMNS.split(',').count(), "{text}");
        assert!(text.contains(",,"));
    }

    /// Jumps past their limit, then the marker: its window is written all the same, from before the press
    /// to the end, a second press in it is the same test, and no frame is in it twice.
    #[test]
    fn a_mark_is_written_whatever_came_before() {
        let mut r = Recorder::default();
        let (mut at, mut told) = (0.0, Vec::new());
        // (A picture that jumps for good and comes back, over and over.)
        for n in 0..(MOST + 5) * 300 {
            at = n as f32 / 30.0;
            let picture = if n % 300 >= 150 && n % 300 < 180 { 0.4 } else { 0.08 };
            told.extend(r.next(sample(at, picture, 0.002), 0));
        }
        assert!(told.len() as u32 == MOST && r.suppressed > 0);
        let (began, mut parts) = (at, Vec::new());
        for n in 1..=400 {
            let s = sample(at + n as f32 / 30.0, 0.08, 0.002);
            parts.extend(r.next(s, u32::from(n == 30 || n == 90)));
            // The game closed now loses a second at most.
            if (60..240).contains(&n) {
                let last = parts.last().unwrap().lines.last().unwrap().at;
                assert!(s.at - last < 1.05);
            }
        }
        let frames: Vec<f32> = parts.iter().flat_map(|m| m.lines.iter().map(|l| l.at)).collect();
        assert!(frames.windows(2).all(|w| w[1] > w[0]));
        let end = parts.last().unwrap();
        let whole = end.end.unwrap();
        assert!(parts.iter().all(|m| m.id == end.id && m.cause == "mark") && parts.iter().filter(|m| m.end.is_some()).count() == 1);
        assert_eq!((whole.written as usize, end.grouped, whole.read), (frames.len(), 1, 0));
        // Two seconds before the press, six from it and two after.
        assert!(frames[0] < began + 1.0 - 1.9 && *frames.last().unwrap() > began + 1.0 + 7.9);
    }

    fn read(p: f32, s: f32, state: &'static str) -> Units {
        let asked = crate::ambient::units::Asked { serial: 7, new: state != "v13", state, lowest: 0.03, inside: 0.03, reference: 0.0625, known: 1.0 };
        Units { asked: Some(asked), read: [1.0 / p, p, 0.03 * p / 0.0625, 1.0], factor: p / 0.0625, last: [s, 1.0 / s], last_why: "", same: Some(true), upscaler: f32::NAN }
    }

    /// Written by the recorder's own code to a file, closed, opened again: the numbers are the same, bit for bit,
    /// what is zero or none is told from what is not known, and v13's columns are where they were.
    #[test]
    fn the_file_reads_back_as_it_was_written() {
        let file = std::env::temp_dir().join(format!("light-trace-test-{}.csv", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let values = [1.0f32, 0.062_499_996, 3.051_757_8e-5, 1.234_567_8e-30, 1e-45, 0.0, f32::NAN, f32::INFINITY, 16_777_217.0, 0.1];
        let mut lines: Vec<Sample> = values.iter().map(|&p| Sample { units: Units { read: [1.0 / p, p, 0.0, 1.0], ..read(1.0, 0.5, "new") }, ..sample(1.0, 0.1, 0.1) }).collect();
        lines.push(sample(2.0, 0.1, 0.1));
        let m = |lines: &[Sample]| Moment { id: 1, cause: "mark", began: 1.0, held: None, grouped: 0, lines: lines.to_vec(), end: None };
        // In two parts, as a mark's.
        append(&file, &m(&lines[..4])).unwrap();
        append(&file, &m(&lines[4..])).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        std::fs::remove_file(&file).unwrap();
        let mut rows = text.lines().map(|l| l.split(',').collect::<Vec<_>>());
        let names = rows.next().unwrap();
        assert_eq!((names[0], names[22], names[33], names[34]), ("event", "const_exposure_scale", "local_exposure", "schema"));
        let at = |name: &str| names.iter().position(|n| *n == name).unwrap_or_else(|| panic!("{name}"));
        let rows: Vec<_> = rows.collect();
        assert_eq!(rows.len(), values.len() + 1);
        for (row, p) in rows.iter().zip(values) {
            assert_eq!(row.len(), names.len());
            let back: f32 = row[at("p_read")].parse().unwrap();
            assert!(back.to_bits() == p.to_bits() || (back.is_nan() && p.is_nan()), "{back} {p}");
            assert_eq!(u32::from_str_radix(&row[at("p_read_bits")][2..], 16).unwrap(), p.to_bits());
            assert_eq!((row[at("final_scale")], row[at("const_exposure_scale")], row[at("schema")]), ("0.5", "0.5", "14"));
        }
        let none = rows.last().unwrap();
        assert!(["p_read", "final_scale", "p_gap_ev", "q", "upscaler_p", "floor_sent", "raise_serial"].iter().all(|n| none[at(n)].is_empty()));
        assert_eq!((none[at("units_used")], none[at("units_why")]), ("", "no pass of ours in this frame"));
    }

    /// A room marked with v13: the middle of three windows. Not where the pre-exposure moves, where it is not
    /// read, in a street, or with `new` in use; and the second of a session does not take the first's place.
    #[test]
    fn the_reference_is_a_still_rooms() {
        let mut finder = Reference::default();
        let mut told = |p: &dyn Fn(f32) -> f32, outdoors: f32, new: bool, good: bool| {
            (0..150).find_map(|n| {
                let at = n as f32 / 15.0;
                let p = p(at);
                let units = if good { read(p, 1.0 / p, "v13") } else { Units::NONE };
                let config = Config { indirect: "stabilized", new_units: new, ..Config::default() };
                finder.next(&Sample { units, outdoors, config, ..sample(at, 0.1, 0.1) }, u32::from(n == 15 || n == 40))
            })
        };
        assert!(told(&|t| if t < 4.0 { 0.1 } else { 0.8 }, 0.0, false, true).unwrap().is_err());
        assert!(told(&|_| 0.1, 1.0, false, true).unwrap().is_err());
        assert!(told(&|_| 0.1, -1.0, false, true).unwrap().is_err());
        assert!(told(&|_| 0.1, 0.0, true, true).unwrap().is_err());
        assert!(told(&|_| 0.1, 0.0, false, false).unwrap().is_err());
        let first = told(&|t| 0.0625 * (0.05 * (t * 9.0).sin()).exp2(), 0.0, false, true).unwrap().unwrap();
        assert!(first.first && (first.p / 0.0625).log2().abs() < 0.02 && first.windows.len() == 3 && first.spread < 0.12, "{first:?}");
        assert!(!told(&|_| 0.5, 0.0, false, true).unwrap().unwrap().first);
    }

    /// The marker's other use is the panel: without a mark nothing is taken. And what the summary says.
    #[test]
    fn the_summary_says_what_was_not_read() {
        let mut cover = Cover::default();
        let mut last = None;
        for n in 0..Cover::SOON {
            let mut units = read(0.5, 2.0, "the program has no such buffer");
            units.read[3] = 0.0;
            assert!(!units.good() && units.used() == ("v13", "the program has no such buffer"), "{n}");
            last = cover.next(&Sample { units, ..sample(0.0, 0.1, 0.1) }).or(last);
        }
        let said = last.unwrap();
        assert!(said.contains("NO SCALE VALIDATED") && said.contains("the program has no such buffer: 300"), "{said}");
        // One frame that does not read between those that do is told as what it was.
        let mut bad = read(0.5, 2.0, "new");
        assert_eq!(bad.used(), ("new", ""));
        bad.read[3] = 3.0;
        assert_eq!(bad.used(), ("v13", "the two numbers are not each other's inverse"));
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
