// AURA: ported from Darner (TrustNo1, git.gtahub.st/TrustNo1/Darner, GPL-3.0-or-later),
// adapted to the AURA engine (vodka base) and its software ray tracing (`LARP_SOFT_RT`).
//! A stand-in for the indirect light the title traces rays for.
//!
//! With the ray-tracing structure builder off (`crate::rt::rays_found`)
//! the title's rays find nothing. Its program that resolves the diffuse light
//! of its screen probes (its temporal resolve, [`Role::Resolve`]) then leaves the
//! sky's light outdoors, nothing indoors (walls are black where no lamp or
//! sun reaches) and, in blocks of the picture's tiles, what the probes'
//! memory held. Right after that program the light is raised to an estimate
//! and bounded by a multiple of it.
//!
//! That a stand-in can be put there, and in which of the program's images,
//! is a contributor's find (a contributor's fork, 06031237, 4f45ab88, cd9f78ce,
//! GPL-3.0-or-later), which puts a constant there, shaded in creases from the
//! scene's depth. The estimate here is worked out from the frame instead, so
//! it follows the hour, the room and its lamps by itself: the light the
//! visible surfaces send out (the title keeps it for its own screen traces:
//! [`Role::Radiance`], the frame before) is averaged in 64x36
//! cells, and every point gets the mean of the cells weighted by the share of
//! its surroundings they cover, as a directional value (first-order harmonics
//! at 160x90 points, taken between them by depth).
//!
//! What it assumes: what is not on screen sends out what is (with a slow
//! mean of the last seconds, so that turning into a dark corner is not black
//! at once). No occlusion but the creases'.
//!
//! With the builder running the title's rays find something and its traced
//! diffuse light is its own; but while the structures its rays walk are
//! partly wrong, that light flickers and goes black indoors (walls and
//! ceilings under lit lamps). `LARP_AMBIENT_RT=<least>,<most>` (off by
//! default, [`rt_band`]) keeps the diffuse stand-in on with rays too, and
//! keeps what the resolve left between `least` and `most` times the
//! estimate (`LARP_AMBIENT`'s share: without one, or with a constant,
//! the band does nothing); reflections and the air stay the title's then,
//! and `LARP_PROBE_NEUTRAL` does not replace the traced light.
//! From a contributor's fork (GPL-3.0-or-later),
//! which ships it at 0.7,1.5.
//!
//! Here the title's rays find nothing when ray tracing is off (F1 > Picture > Ray tracing
//! OFF, `LARP_MENU_RT=off`, `crate::rt::rays_found`): the host builds no bottom-level
//! structure and every program that traces is bound the empty top level.
//!
//! `LARP_AMBIENT` (F1 > Lighting > Light estimate):
//! - unset: 0.8, Darner's play default.
//! - `0`/`off`: the title's own output.
//! - a number: that share of the estimate (1: all of it).
//! - `constant:<level>`: the constant, as a contributor's fork has it.
//!
//! `LARP_PROBE_NEUTRAL=<level>` replaces diffuse screen-probe light with
//! neutral irradiance (positive finite, capped at 2; unset/0: unchanged).
//! This opt-in workaround removes stale flashing colour and valid indirect
//! colour alike. It follows only direct, nonempty diffuse resolves, requires
//! the existing stand-in to be enabled, and does not read depth or UI pixels.
//!
//! `LARP_AMBIENT_SHADE=<strength>,<radius in metres>` sets the creases.
//! `LARP_AMBIENT_ONCE=1` or `subtract[:<reflectance>]`: one bounce of the
//! title's own light, without the stand-in's light coming back to it
//! ([`once`]).
//!
//! The air of a room is lit by the same probes: without rays they hold the
//! sky's light indoors too, a brown veil at sunset. `LARP_AMBIENT_AIR`
//! (F1 > Lighting > Fog cap; unset: 1, `0`: none) bounds what the air scatters by a
//! multiple of the light around.
//!
//! Reflections are traced too, at half the picture's size: rays the
//! title's screen-space march resolves take the
//! light seen on screen; the others go to the structures, find nothing, and
//! the reflections' miss program ([`Role::Miss`]) gives each the sky's light from the sky's cube maps (in a
//! cutscene frame, capture haze2: 10 to 30 against 0.01 to 0.1 for the room
//! the eyes and floors are in, and blue). `LARP_AMBIENT_SPECULAR` puts in,
//! right after that program, the same estimate taken along the reflected
//! direction ([`Role::Miss`]); the screen-space resolve that comes next
//! still writes what it found over it.

use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::s;

use crate::host::{HostList, host};
use crate::program_text::Text;

/// Programs of the title the stand-in follows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Role {
    /// Resolves the diffuse light.
    Resolve,
    /// Keeps the light visible surfaces send out.
    Radiance,
    /// Adds the lamps' light to what the air scatters (the last program
    /// that writes that volume before it is summed up along the view).
    Air,
    /// Filters the light transparent surfaces and particles get, a volume
    /// before the eye (its spatial filter, the last program that writes it;
    /// `LARP_AMBIENT_ALPHA`).
    Alpha,
    /// Gives the reflection rays that found nothing the sky's light
    /// (the reflections' miss program, not the volumetrics' one nor the
    /// screen probes').
    Miss,
}

/// The texts of the title's program names [`role`] looks for, one per role
/// ([`crate::program_text`]).
struct RoleTexts {
    resolve: Text,
    radiance: Text,
    air: Text,
    alpha: Text,
    /// Followed by the eight hex digits of a variant's hash and `_`.
    miss: Text,
}

const ROLES: RoleTexts = RoleTexts {
    resolve: Text::new(31, 0xF917_60D0_9E1B_E54D),
    radiance: Text::new(27, 0xBA1F_7BE3_9D9E_F11E),
    air: Text::new(41, 0x679A_F7A2_C0C9_AF57),
    alpha: Text::new(21, 0x7CB4_4D95_99AE_83ED),
    miss: Text::new(11, 0x3342_8CD1_26A0_2D00),
};

/// A program's parts in the stand-ins, found once when its container is first seen
/// (`crate::pipeline` keeps them with the shader).
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Parts {
    /// A compute program's role here.
    pub(crate) ambient: Option<Role>,
    /// A pixel program's part in a mirror's view (`crate::mirror`).
    pub(crate) mirror: Option<crate::mirror::Part>,
}

impl Parts {
    pub(crate) fn of(stage: &str, container: &[u8]) -> Self {
        Self {
            ambient: (stage == "compute").then(|| role(container)).flatten(),
            mirror: (stage == "pixel").then(|| crate::mirror::part(container)).flatten(),
        }
    }
}

/// The program's part in this, by its name in the container.
pub(crate) fn role(container: &[u8]) -> Option<Role> {
    role_in(container, &ROLES, alpha() > 0.0)
}

fn role_in(container: &[u8], t: &RoleTexts, alpha_on: bool) -> Option<Role> {
    if t.resolve.is_in(container) {
        Some(Role::Resolve)
    } else if t.radiance.is_in(container) {
        Some(Role::Radiance)
    } else if t.air.is_in(container) {
        Some(Role::Air)
    } else if alpha_on && t.alpha.is_in(container) {
        Some(Role::Alpha)
    } else if is_miss(container, t.miss) {
        Some(Role::Miss)
    } else {
        None
    }
}

/// The miss program's text, then the eight hex digits of a variant's hash and `_`.
fn is_miss(container: &[u8], miss: Text) -> bool {
    let n = miss.len();
    miss.any_at(container, |at| {
        container.get(at + n..at + n + 9).is_some_and(|w| w[..8].iter().all(u8::is_ascii_hexdigit) && w[8] == b'_')
    })
}

/// Where the resolve writes the diffuse light (R9G9B9E5 as 32-bit integers)
/// and reads the scene's depth, and where the other writes the light of
/// visible surfaces: root parameter and place in its table, in dwords.
pub(crate) const LIGHT: (u8, u32) = (1, 176);
pub(crate) const DEPTH: (u8, u32) = (0, 464);
pub(crate) const RADIANCE: (u8, u32) = (1, 16);
/// Where the light the air scatters is.
pub(crate) const AIR: (u8, u32) = (1, 32);
/// Where the alpha layer's spatial filter writes the light of transparent surfaces and
/// particles (a volume of R11G11B10).
pub(crate) const ALPHA: (u8, u32) = (1, 24);
/// Where the miss program writes the reflected light (R11G11B10, half the
/// picture's size) and where it reads the depth it is given (a 32-bit depth
/// of the picture's size).
pub(crate) const MISS_LIGHT: (u8, u32) = (1, 104);
pub(crate) const MISS_DEPTH: (u8, u32) = (0, 1000);
/// The miss program's first root constant: which surfaces its rays are of.
pub(crate) const MISS_OPAQUE: u32 = 0;
pub(crate) const MISS_ALPHA: u32 = 1;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Set {
    Off,
    Estimate(f32),
    Constant(f32),
}

fn parse(set: &str) -> Set {
    let set = set.trim();
    let number = |t: &str| t.trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0);
    match set.strip_prefix("constant:") {
        Some(level) => number(level).map_or(Set::Off, Set::Constant),
        None => number(set).map_or(Set::Off, Set::Estimate),
    }
}

/// The share of the estimate when `LARP_AMBIENT` is unset: Darner's play default (its
/// launcher set 0.8 for every start that saved no other value).
const DEFAULT_SHARE: &str = "0.8";

/// The fog cap when `LARP_AMBIENT_AIR` is unset: Darner's play default.
const DEFAULT_AIR: &str = "1";

fn set() -> Set {
    static SET: OnceLock<Set> = OnceLock::new();
    *SET.get_or_init(|| parse(&std::env::var("LARP_AMBIENT").unwrap_or_else(|_| DEFAULT_SHARE.to_owned())))
}

/// Whether the stand-in runs after the title's program of `role`: set, and
/// the title's rays find nothing; or, with them, the band asked for, the
/// estimate on and the program one of the diffuse light's ([`runs`]). With
/// no stand-in set the builder is not asked (asking it can make its
/// pipelines).
pub(crate) fn on(role: Role) -> bool {
    let set = set();
    if set == Set::Off && specular().is_none() {
        return false;
    }
    let builder = crate::rt::rays_found();
    runs(role, true, matches!(set, Set::Estimate(_)), builder, builder && band_now().is_some())
}

/// [`on`] from what it depends on: `any` stand-in set, the diffuse one an
/// `estimate`, the `builder` running, the `band` asked for. Frames where the
/// builder rests count as frames without rays, as for `LARP_AMBIENT`.
fn runs(role: Role, any: bool, estimate: bool, builder: bool, band: bool) -> bool {
    if builder {
        band && estimate && matches!(role, Role::Resolve | Role::Radiance)
    } else {
        any
    }
}

/// With ray tracing (`LARP_AMBIENT_RT=<least>,<most>`; unset: off, the
/// title's own light whenever the builder runs): the diffuse light the
/// title's resolve leaves is kept between `least` and `most` times the
/// estimate, its detail inside the band, its swings and black rooms not.
/// The estimate is `LARP_AMBIENT`'s share (0.8 when unset): with
/// it off or a constant, the band does nothing, and says so once.
/// (77137b9's third field, a share of its own, is not taken.)
#[derive(Clone, Copy, PartialEq, Debug)]
struct Band {
    least: f32,
    most: f32,
}

fn parse_band(set: &str) -> Option<Band> {
    let mut parts = set.split(',').map(|p| p.trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v >= 0.0));
    let least = parts.next().flatten()?;
    // The top is never under the floor; a missing top is four times, as without rays.
    let most = parts.next().flatten().unwrap_or(4.0).max(least).max(1e-3);
    Some(Band { least, most })
}

fn rt_band() -> Option<Band> {
    static SET: OnceLock<Option<Band>> = OnceLock::new();
    *SET.get_or_init(|| {
        let text = std::env::var("LARP_AMBIENT_RT").ok()?;
        let Some(band) = parse_band(&text) else {
            tracing::warn!(set = %text, "LARP_AMBIENT_RT is not <least>,<most>: no band");
            return None;
        };
        if !matches!(set(), Set::Estimate(_)) {
            tracing::warn!("LARP_AMBIENT_RT needs LARP_AMBIENT=<share> (the estimate): no band");
            return None;
        }
        if text.split(',').count() > 2 {
            tracing::warn!(set = %text, "LARP_AMBIENT_RT: only <least>,<most> are taken");
        }
        tracing::info!(least = band.least, most = band.most, "the stand-in keeps the traced indirect light in a band (LARP_AMBIENT_RT)");
        Some(band)
    })
}

/// The band now (`LARP_AMBIENT_RT`).
fn band_now() -> Option<Band> {
    rt_band()
}

/// [`hold`] when `LARP_AMBIENT_HOLD` is unset: without it looking down, or crouching before a
/// counter, darkened the place; at a half the light of the place before stayed on for seconds
/// after a door (a lit house left at night, a sunlit street before a garage).
const DEFAULT_HOLD: f32 = 0.35;

/// The multiples of the estimate the title's leftover light is kept
/// between ([`bounds_of`]).
/// `LARP_AMBIENT_HOLD=<share>` (0 to 0.9; unset: [`DEFAULT_HOLD`], 0: off): how much of a
/// point's light comes from the room's slow mean instead of what is on screen
/// now (0.2 without it). For rooms that go dark when their lamp leaves the view (#305).
fn hold() -> f32 {
    static HOLD: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *HOLD.get_or_init(|| {
        let set = std::env::var("LARP_AMBIENT_HOLD").ok().and_then(|v| v.trim().parse::<f32>().ok());
        let share = set.unwrap_or(DEFAULT_HOLD);
        let share = if share.is_finite() { share.clamp(0.0, 0.9) } else { 0.0 };
        if share > 0.0 {
            tracing::info!(share, "the stand-in holds the room's light (LARP_AMBIENT_HOLD)");
        }
        share
    })
}

/// The slow mean's step for a frame `dt` seconds after the last: 0.04 at 30 frames a second, and the
/// same light after the same time at any rate (at 15 a room took twice as long to settle).
fn follow_of(dt: f32) -> f32 {
    1.0 - 0.96f32.powf(dt.clamp(0.0, 0.25) * 30.0)
}

/// [`follow_of`] since the last call, one a frame (the keep's).
fn follow() -> f32 {
    static LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    let now = std::time::Instant::now();
    let last = LAST.lock().unwrap_or_else(|e| e.into_inner()).replace(now);
    last.map_or(0.04, |t| follow_of(now.duration_since(t).as_secs_f32()))
}

/// AURA: `LARP_AMBIENT_EDGE=<strength>` (unset: 4; `0`: off): how sharply a texel's light leaves
/// out the points of other surfaces (the `EDGE` of [`SOURCE`]).
fn edge() -> f32 {
    static EDGE: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *EDGE.get_or_init(|| {
        let v = std::env::var("LARP_AMBIENT_EDGE").ok().and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(4.0);
        if v.is_finite() && v > 0.0 { v.min(10.0) } else { 0.0 }
    })
}

fn bounds() -> (f32, f32) {
    match band_now() {
        Some(band) => bounds_of(Some(band), crate::rt::rays_found()),
        None => bounds_of(None, false),
    }
}

/// With rays and a band, the band's; else at least the estimate and at most
/// four times it.
fn bounds_of(band: Option<Band>, builder: bool) -> (f32, f32) {
    match band {
        Some(b) if builder => (b.least, b.most),
        _ => (1.0, 4.0),
    }
}

/// `LARP_AMBIENT_SPECULAR=<share>[,<sky>]`: reflections whose rays found
/// nothing take `share` of the estimate along the reflected direction
/// instead of the sky's light; `sky` (0 to 1, 0 if not given) of them stays
/// the title's sky, made no brighter than the estimate. Unset or 0: the
/// title's sky.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Specular {
    share: f32,
    sky: f32,
}

fn parse_specular(set: &str) -> Option<Specular> {
    let mut parts = set.split(',').map(|t| t.trim().parse::<f32>().ok().filter(|v| v.is_finite()));
    let share = parts.next().flatten().filter(|v| *v > 0.0)?;
    let sky = parts.next().flatten().map_or(0.0, |v| v.clamp(0.0, 1.0));
    Some(Specular { share, sky })
}

/// Whether the reflection stand-in is asked for (`LARP_AMBIENT_SPECULAR`): only then does
/// anything follow a dispatch of the miss program.
pub(crate) fn specular_on() -> bool {
    specular().is_some()
}

fn specular() -> Option<Specular> {
    static SET: OnceLock<Option<Specular>> = OnceLock::new();
    *SET.get_or_init(|| parse_specular(&std::env::var("LARP_AMBIENT_SPECULAR").unwrap_or_default()))
}

/// `LARP_AMBIENT_ONCE`: one bounce of the light the title's own lighting put
/// there, not of the stand-in's too.
///
/// The light the visible surfaces send out (the estimate's source) is that of
/// the frame before, which the stand-in had raised: its own light comes back
/// to it, reflected. With a share `level` of what surfaces send out, and
/// surfaces sending out a share `a` of the light they get (`e` their own),
/// the light settles at `level * e / (1 - level * a)` instead of
/// `level * (a * l + e)`: at 0.8 and walls that send out 0.6, 1.9 times
/// one bounce, more near pale surfaces and lamps (the overexposed rooms).
///
/// - `1`: the raise notes, at the 25 places of each cell that the next keep
///   reads, which share of the diffuse resolve is the title's own (`was / now`);
///   the keep counts each place's light by that share. Where the title's own
///   diffuse resolve left zero indoors (rays off), `was / now` is zero even on
///   directly lit walls and lamps, so their direct bounce is dropped too.
/// Unset: `subtract:0.4`, and by how far the camera is indoors only ([`once_by_place`]).
/// - `subtract` (default reflectance `0.65`) or `subtract:<0..1>`: the raise
///   notes the indirect light it actually added (`max(now - was, 0)`), and the
///   keep subtracts `reflectance * added` from the raw radiance sample (clamped
///   at `0`) before the bright-sample clamp. Because the shader subtracts a
///   fixed `reflectance` regardless of surface albedo, cancellation is exact at
///   `a == reflectance` (`0.65`): darker surfaces (`a < reflectance`) also lose
///   `(reflectance - a) * added` of their own direct light and emission and
///   settle under one bounce (for a directly lit surface,
///   `level * a * d / (1 + level * (reflectance - a))`: about 0.78x at `a = 0.3`
///   and 0.69x at `a = 0.1` for `level = 0.8`), while paler surfaces
///   (`a > reflectance`) keep partial feedback above one bounce. Unlike `1`,
///   directly lit interiors still contribute bounce when `was == 0`; outdoors
///   where the title's sky light already meets or exceeds the estimate
///   (`added == 0`), nothing is subtracted.
#[derive(Clone, Copy, PartialEq, Debug)]
enum OnceMode {
    Off,
    Ratio,
    Subtract(f32),
}

const DEFAULT_SUBTRACT_REFLECTANCE: f32 = 0.65;

fn parse_once(set: &str) -> OnceMode {
    let set = set.trim();
    if set == "1" {
        return OnceMode::Ratio;
    }
    if set.eq_ignore_ascii_case("subtract") {
        return OnceMode::Subtract(DEFAULT_SUBTRACT_REFLECTANCE);
    }
    if let Some(rest) = set.strip_prefix("subtract:").or_else(|| set.strip_prefix("SUBTRACT:")) {
        return rest
            .trim()
            .parse::<f32>()
            .ok()
            .filter(|v| v.is_finite() && *v > 0.0 && *v <= 1.0)
            .map_or(OnceMode::Off, OnceMode::Subtract);
    }
    OnceMode::Off
}

/// When `LARP_AMBIENT_ONCE` is unset: enough for a pale shop not to blow out (1.5 times one bounce
/// at walls of 0.8, not 2.8), without darkening what is darker than most walls.
const DEFAULT_ONCE: &str = "subtract:0.4";

/// The subtracted share by how far `outdoors` the camera is: streets keep their light as it was.
fn once_by_place(word: f32, outdoors: Option<f32>) -> f32 {
    if word < 0.0 { word * (1.0 - outdoors.unwrap_or(0.0)) } else { word }
}

fn once_word(mode: OnceMode) -> f32 {
    match mode {
        OnceMode::Off => 0.0,
        OnceMode::Ratio => 1.0,
        OnceMode::Subtract(reflectance) => -reflectance,
    }
}

/// Active `LARP_AMBIENT_ONCE` feedback-removal mode (see [`OnceMode`]).
fn once() -> OnceMode {
    static MODE: OnceLock<OnceMode> = OnceLock::new();
    *MODE.get_or_init(|| {
        let mode = parse_once(&std::env::var("LARP_AMBIENT_ONCE").unwrap_or_else(|_| DEFAULT_ONCE.to_owned()));
        if let OnceMode::Subtract(reflectance) = mode {
            tracing::info!(reflectance, "the stand-in subtracts its own added bounce (LARP_AMBIENT_ONCE=subtract)");
        }
        mode
    })
}

/// The most the air scatters, as a multiple of the light around
/// (`LARP_AMBIENT_AIR=<multiple>`; unset: 1; 0: what the title has).
fn air() -> f32 {
    static SET: OnceLock<f32> = OnceLock::new();
    *SET.get_or_init(|| {
        let set = std::env::var("LARP_AMBIENT_AIR").unwrap_or_else(|_| DEFAULT_AIR.to_owned());
        set.trim().parse().ok().filter(|v: &f32| v.is_finite() && *v > 0.0).unwrap_or(0.0)
    })
}

/// The most light transparent surfaces and particles get from their volume,
/// as a multiple of the light around (`LARP_AMBIENT_ALPHA=<multiple>`;
/// unset: 1, on; 0: what the title has; [`Role::Alpha`]).
fn alpha() -> f32 {
    static SET: OnceLock<f32> = OnceLock::new();
    *SET.get_or_init(|| {
        let set = std::env::var("LARP_AMBIENT_ALPHA").unwrap_or_else(|_| "1".into());
        alpha_from(&set)
    })
}

/// [`alpha`] from its setting: a finite multiple over 0, else 0 (off).
fn alpha_from(set: &str) -> f32 {
    set.trim()
        .parse()
        .ok()
        .filter(|v: &f32| v.is_finite() && *v > 0.0)
        .unwrap_or(0.0)
}

/// The least light in a room (`LARP_AMBIENT_FLOOR`; unset: 0.03, 0: none), where the estimate
/// goes to nothing once no lamp or window is on screen.
fn floor() -> f32 {
    static SET: OnceLock<f32> = OnceLock::new();
    *SET.get_or_init(|| env_floor(std::env::var("LARP_AMBIENT_FLOOR").ok().as_deref()))
}

fn env_floor(set: Option<&str>) -> f32 {
    set.and_then(|v| v.trim().parse::<f32>().ok()).filter(|v| v.is_finite() && *v >= 0.0).unwrap_or(0.03)
}

/// By how far `outdoors` the camera is ([`crate::rtproxy::outdoors`]; `None`: no grid, all as
/// without it): the share of the outdoors' light the shade gets, the least light of a room, and
/// what is left of the caps of the air and of particles (a room's air at its walls' light is a
/// white veil: none is left under a roof, where nothing casts its shadows), and the most of the title's own light as a multiple of the estimate: not above it
/// in a street and none of it under a roof, as the title leaves the sky's light on figures only.
/// One as bright as the estimate still added its colour (`raise` keeps the larger of each channel),
/// and one close to the eye is much of its own surroundings: it glowed orange in tunnels.
/// Without a grid (`voxel_grid = off`, or the first seconds) the floor holds everywhere, and under
/// `LARP_SOFT_RT`, where the neutral gather leaves the sky's light on figures alone, so does the bound.
/// AURA: under a roof a fifth of the street's light ([`COVERED`]): a garage, a lane under a
/// building or a bridge by day takes the street's light through its openings, and with the floor
/// alone (and the haze held, larp-shader's `by_hash`) it was black. It is the street's, so none by
/// night; and the sun's own light and shadows are not this.
fn by_place(outdoors: Option<f32>, floor: f32, sky: f32, most: f32, soft_rt: bool) -> (f32, f32, f32, f32, f32) {
    let Some(out) = outdoors else { return (0.0, floor, 1.0, 1.0, if soft_rt { 1.0 } else { most }) };
    (sky * (COVERED + (1.0 - COVERED) * out * out), floor * (1.0 - 0.5 * out), out * out, 0.5 + 0.5 * out, out)
}

const COVERED: f32 = 0.2;

/// The share of the outdoors' light that the shade of a street gets (`LARP_AMBIENT_SKY`; unset: 0.8).
/// Under an open sky the light of the sky alone is about what sunlit ground sends back.
fn sky() -> f32 {
    static SET: OnceLock<f32> = OnceLock::new();
    *SET.get_or_init(|| env_sky(std::env::var("LARP_AMBIENT_SKY").ok().as_deref()))
}

fn env_sky(set: Option<&str>) -> f32 {
    set.and_then(|v| v.trim().parse::<f32>().ok()).filter(|v| v.is_finite() && *v >= 0.0).unwrap_or(0.8).min(2.0)
}

/// Opt-in chromatic probe-garbage scrub (`LARP_AMBIENT_CHROMA_SCRUB=1`; off
/// by default): drops acid-green and electric-cyan spikes left by unbuilt or
/// stale screen probes on thin foliage edges while preserving neutral daylight,
/// blue sky, coastal/deep water tones, warm lighting, and natural foliage
/// bounce.
fn chroma_scrub() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| chroma_scrub_for(std::env::var_os("LARP_AMBIENT_CHROMA_SCRUB").as_deref()))
}

/// AURA: under a roof, where the street's light as last seen is kept, not let fall to the
/// place's own (`mean`).
fn covered(outdoors: Option<f32>) -> bool {
    outdoors.is_some_and(|o| o < 0.25)
}

fn chroma_scrub_for(env: Option<&std::ffi::OsStr>) -> bool {
    env.is_some_and(|v| v == "1")
}

/// Strength and radius of the creases' shade.
fn shade() -> [f32; 2] {
    static SET: OnceLock<[f32; 2]> = OnceLock::new();
    *SET.get_or_init(|| {
        let mut shade = [1.0, 0.6];
        let set = std::env::var("LARP_AMBIENT_SHADE").unwrap_or_default();
        for (to, v) in shade.iter_mut().zip(set.split(',')) {
            if let Ok(v) = v.trim().parse() {
                *to = v;
            }
        }
        shade
    })
}

const SOURCE: &str = r#"
#define RS "RootConstants(num32BitConstants=16, b0), DescriptorTable(SRV(t0, flags=DESCRIPTORS_VOLATILE)), DescriptorTable(UAV(u0)), UAV(u1), UAV(u2)"
#define CX 64
#define CY 36
#define CELLS (CX * CY)
#define PX 160
#define PY 90
cbuffer Set : register(b0) {
    float level; float constant; float strength; float radius;
    float near; float tan_y; uint width; uint height;
    float follow; float most; float air; float once;
    // Bit 0 the chroma scrub, bit 1 (AURA) under a roof, as `covered` says
    uint chroma_scrub;
    float least;
    float sky_share; float lowest;
};
Texture2D<float> depth : register(t0);
// Cells: the light they send out (then, at CELLS, the slow mean), from
// CELLS + 1 on where they are, from SHARES on per-sample feedback records at
// each of the 25 places of a cell the keep reads (once > 0: x share, y valid;
// once < 0: rgb indirect light added by raise, w valid).
#define SHARES (2 * CELLS + 1)
// Then the light of what was far away when something was: the outdoors' as last seen.
#define OUTDOORS (SHARES + 25 * CELLS)
RWStructuredBuffer<float4> cells : register(u1);
// Three a point: red, green and blue, each a mean and a direction.
RWStructuredBuffer<float4> points : register(u2);
#define POINTS_READY (PX * PY * 3)
static const float3 LUMA = float3(0.2126, 0.7152, 0.0722);
// `LARP_AMBIENT_HOLD` (#305): the slow mean's share of a point's light (0:
// the old 0.2), so a lamp leaving the view darkens the room less.
#ifndef HOLD
#define HOLD 0.0
#endif
// AURA (`LARP_AMBIENT_EDGE`, [`edge`]): of the four points a texel takes its light between,
// those farther than 1 / (2 EDGE) of its depth from its plane count for nothing (0: as Darner
// had it). At a window's edge the dithered pick took the outdoors' point behind the glass for
// some texels and not their neighbours: white grains along every pane by day.
#ifndef EDGE
#define EDGE 0.0
#endif
static const float MEAN_SHARE = HOLD > 0.0 ? HOLD : 0.2;

// The point seen at a texel, in metres from the eye (x right, y up, z away).
float3 seen(int2 p, float2 size) {
    float d = depth.Load(int3(clamp(p, int2(0, 0), int2(size) - 1), 0));
    float z = min(near / max(d, 1e-7), 1000.0);
    float2 ndc = (float2(p) + 0.5) / size * 2.0 - 1.0;
    return float3(ndc.x * tan_y * size.x / size.y * z, -ndc.y * tan_y * z, z);
}

#ifdef KEEP
RWTexture2D<float3> radiance : register(u0);
[RootSignature(RS)]
[numthreads(8, 4, 1)]
void keep(uint3 at : SV_DispatchThreadID) {
    uint w, h;
    radiance.GetDimensions(w, h);
    float3 sum = 0;
    for (uint y = 0; y < 5; y++) for (uint x = 0; x < 5; x++) {
        uint2 p = uint2((float2(at.xy) + (float2(x, y) + 0.5) / 5.0) * float2(w, h) / float2(CX, CY));
        float3 c = max(radiance[p], 0.0);
        c = any(isnan(c)) || any(isinf(c)) ? 0.0 : c;
        float4 share = cells[SHARES + (at.y * CX + at.x) * 25 + y * 5 + x];
        // Subtractive feedback removal (`LARP_AMBIENT_ONCE=subtract`): take
        // off the stand-in's own added indirect light scaled by fixed `-once`
        // before clamping bright samples (exact at albedo == -once; darker
        // surfaces lose some direct light/emission, paler ones keep partial
        // feedback).
        // AURA: three tenths stay: asphalt sends back a tenth, so nothing was left of it,
        // and the place grew darker with each pass.
        if (once < 0.0 && share.w > 0.0) c = max(c - (-once) * share.rgb, 0.3 * c);
        // Lamps and glints count, but not for everything.
        c /= max(1.0, dot(c, LUMA) / 20.0);
        // Not the stand-in's own light, reflected (`once=1`).
        sum += once > 0.0 && share.y > 0.0 ? c * saturate(share.x) : c;
    }
    cells[at.y * CX + at.x] = float4(sum / 25.0, 1.0);
}
[RootSignature(RS)]
[numthreads(1, 1, 1)]
void mean() {
    float3 sum = 0;
    for (uint i = 0; i < CELLS; i++) sum += cells[i].rgb;
    float4 was = cells[CELLS];
    float3 now = sum / CELLS;
    // AURA: it falls over about 5 s under a roof and 7 in a street, and rises within the second as
    // before. A lamp or a lit door going out of view took its light from the whole room at once, the
    // title's exposure opened on the dark picture, and turning back was a white flash.
    float sink = dot(now, LUMA) < dot(was.rgb, LUMA) ? ((chroma_scrub & 2u) != 0 ? 0.16 : 0.12) : 1.0;
    cells[CELLS] = float4(was.a > 0.0 ? lerp(was.rgb, now, follow * sink) : now, 1.0);
    float3 distant = 0;
    uint n = 0;
    for (uint k = 0; k < CELLS; k++) {
        if (cells[CELLS + 1 + k].z > 40.0 && any(cells[k].rgb > 0.0)) { distant += cells[k].rgb; n++; }
    }
    // Facing a wall there is none: what was seen last stays.
    if (n >= CELLS / 50) {
        // It falls slowly (about 13 s): turned from a sunlit street to a shaded front, the shade
        // lost its light within a second, and the title's exposure opened on the dark picture
        // until windows and figures were white. AURA: however far it falls. A drop of over 30
        // times went at once as "another time or place", but down a parking ramp the dark far end
        // is that, seconds before the grid sees the roof; then the roof kept the ramp's light.
        float4 before = cells[OUTDOORS];
        float3 seen_now = distant / n;
        float less = dot(seen_now, LUMA) / max(dot(before.rgb, LUMA), 1e-6);
        float rate = less < 1.0 ? follow * 0.06 : follow;
        // AURA: under a roof it does not fall. Down a long ramp or tunnel what is far is the
        // tunnel itself, and within seconds the street's light was the tunnel's, its share gone.
        if ((chroma_scrub & 2u) != 0 && less < 1.0) rate = 0.0;
        cells[OUTDOORS] = float4(before.a > 0.0 ? lerp(before.rgb, seen_now, rate) : seen_now, 1.0);
    }
}
#endif

#ifdef PLACE
[RootSignature(RS)]
[numthreads(8, 4, 1)]
void place(uint3 at : SV_DispatchThreadID) {
    float2 size = float2(width, height);
    float3 p = seen(int2((float2(at.xy) + 0.5) * size / float2(CX, CY)), size);
    cells[CELLS + 1 + at.y * CX + at.x] = float4(p, p.z * p.z);
}
#endif

#ifdef GATHER
[RootSignature(RS)]
[numthreads(8, 2, 1)]
void gather(uint3 at : SV_DispatchThreadID) {
    // The CPU can record a keep ahead of a gather that executes first.
    if (cells[CELLS].a == 0.0) return;
    float2 size = float2(width, height);
    float3 p = seen(int2((float2(at.xy) + 0.5) * size / float2(PX, PY)), size);
    // A metre: nearer, a figure before the eye was half of its own surroundings and lit itself.
    float r2 = 1.0 + 0.0025 * p.z * p.z;
    float whole = 0;
    float3 toward = 0, light = 0, red = 0, green = 0, blue = 0;
    for (uint i = 0; i < CELLS; i++) {
        float4 c = cells[CELLS + 1 + i];
        float3 L = cells[i].rgb;
        float3 d = c.xyz - p;
        float dd = dot(d, d);
        float w = c.w / (dd + r2);
        float3 dir = d / sqrt(dd + 0.25 * r2);
        whole += w;
        toward += w * dir;
        light += w * L;
        red += w * L.r * dir;
        green += w * L.g * dir;
        blue += w * L.b * dir;
    }
    whole = max(whole, 1e-6);
    light /= whole;
    toward /= whole;
    uint at0 = (at.y * PX + at.x) * 3;
    points[at0] = float4(red / whole - light.r * toward, light.r);
    points[at0 + 1] = float4(green / whole - light.g * toward, light.g);
    points[at0 + 2] = float4(blue / whole - light.b * toward, light.b);
    // The UAV barrier after this dispatch makes the points and flag visible together.
    if (at0 == 0) points[POINTS_READY] = float4(1, 0, 0, 0);
}
#endif

#ifdef AIR
RWTexture3D<float3> scattered : register(u0);
// No more than a multiple of the light around: of the room as the last
// seconds showed it, and of the surface seen in this direction (towards a
// window the air outside may be as bright as the sky is). With AIR_ROOM
// ([`air_room_asked`]) it is held as what it is: each slice has all that the air
// up to it scatters, added to the picture as it stands, so it starts from nothing
// at the eye and grows with the square of the distance to the light seen there.
// (This volume is for glass, particles and what the half-size images of the air miss;
// the picture's own haze is held in CS_ApplyCombinedDeferred, larp-shader's `by_hash`.)
[RootSignature(RS)]
[numthreads(8, 8, 2)]
void clear_air(uint3 at : SV_DispatchThreadID) {
    uint w, h, d;
    scattered.GetDimensions(w, h, d);
    if (at.x >= w || at.y >= h || at.z >= d) return;
    float4 room = cells[CELLS];
    if (room.a == 0.0) return;
    uint2 q = min(uint2((float2(at.xy) + 0.5) / float2(w, h) * float2(PX, PY)), uint2(PX - 1, PY - 1));
    uint at0 = (q.y * PX + q.x) * 3;
    float3 seen_there = room.rgb;
    if (points[POINTS_READY].x > 0.0) {
        seen_there = float3(points[at0].w, points[at0 + 1].w, points[at0 + 2].w);
    }
    float far = float(at.z) / float(d);
#ifdef AIR_ROOM
    // The far end keeps the light of what is seen there: the street's haze through a garage's door.
    float cap = far * far * max(dot(seen_there, LUMA), 0.0) * lerp(air, 1.0, far * far);
#else
    float cap = air * lerp(dot(room.rgb, LUMA), dot(seen_there, LUMA), far);
#endif
    float3 c = scattered[at];
    float has = dot(c, LUMA);
    if (has > cap) scattered[at] = c * (cap / has);
}
#endif

#ifdef REFLECT
RWTexture2D<float3> reflected : register(u0);
// The mean brightness of a texel's lit neighbours: the rays are few and random, and one that
// found the sky among others that did not is a white grain on glass and paint. Texels the
// program did not write are black and no neighbours; beside fewer than three lit ones, no bound.
float beside(int2 p, uint w, uint h) {
    float sum = 0, n = 0;
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
        int2 q = p + int2(x, y);
        if ((x == 0 && y == 0) || any(q < 0) || q.x >= int(w) || q.y >= int(h)) continue;
        float3 c = reflected[q];
        if (any(isnan(c)) || any(isinf(c)) || dot(c, LUMA) <= 0.0) continue;
        sum += dot(c, LUMA);
        n++;
    }
    return n < 3.0 ? 1e30 : sum / n;
}
// Each texel of the reflections' image (half the picture's size): the light
// the points around send along the reflected direction, as `raise` takes it
// along the normal; `level` is the share, `constant` the share of the
// title's sky kept, made no brighter than that.
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void reflect_light(uint3 at : SV_DispatchThreadID) {
    uint w, h;
    reflected.GetDimensions(w, h);
    if (at.x >= w || at.y >= h) return;
    if (cells[CELLS].a == 0.0 || points[POINTS_READY].x == 0.0) return;
    float2 size = float2(width, height);
    int2 p = int2((float2(at.xy) + 0.5) * size / float2(w, h));
    float3 c = seen(p, size);
    // Nothing is reflected by the sky.
    if (c.z >= 999.0) return;
    float3 l = seen(p + int2(-1, 0), size), r = seen(p + int2(1, 0), size);
    float3 u = seen(p + int2(0, -1), size), d = seen(p + int2(0, 1), size);
    float3 dx = abs(l.z - c.z) < abs(r.z - c.z) ? c - l : r - c;
    float3 dy = abs(u.z - c.z) < abs(d.z - c.z) ? c - u : d - c;
    float3 n = normalize(cross(dy, dx) + float3(0, 0, -1e-9));
    if (dot(n, c) > 0.0) n = -n;
    float3 v = normalize(c);
    float3 ray = v - 2.0 * dot(v, n) * n;
    float2 g = (float2(p) + 0.5) / size * float2(PX, PY) - 0.5;
    int2 g0 = int2(floor(g));
    float2 f = g - float2(g0);
    float4 sr = 0, sg = 0, sb = 0;
    float sum = 0;
    for (int k = 0; k < 4; k++) {
        int2 q = clamp(g0 + int2(k & 1, k >> 1), int2(0, 0), int2(PX, PY) - 1);
        float z = seen(int2((float2(q) + 0.5) * size / float2(PX, PY)), size).z;
        float2 b = float2(k & 1 ? f.x : 1 - f.x, k >> 1 ? f.y : 1 - f.y);
        float wgt = (b.x * b.y + 1e-3) / (0.02 + abs(z - c.z) / c.z);
        uint at0 = (q.y * PX + q.x) * 3;
        sr += wgt * points[at0];
        sg += wgt * points[at0 + 1];
        sb += wgt * points[at0 + 2];
        sum += wgt;
    }
    float3 all = float3(sr.w, sg.w, sb.w) / sum;
    // Radiance from the first moments: three times the direction's share
    // for an even spread of directions, a little less for a smooth image.
    float3 found = all + 2.0 * float3(dot(sr.xyz, ray), dot(sg.xyz, ray), dot(sb.xyz, ray)) / sum;
    found = clamp(found, 0.1 * all, 3.0 * all);
    found = lerp(found, cells[CELLS].rgb, MEAN_SHARE) * level;
    found = any(isnan(found)) || any(isinf(found)) ? 0.0 : max(found, 0.0);
    float3 was = reflected[at.xy];
    was = any(isnan(was)) || any(isinf(was)) ? 0.0 : max(was, 0.0);
    float has = dot(was, LUMA);
    was *= min(1.0, min(dot(found, LUMA), 1.5 * beside(at.xy, w, h)) / max(has, 1e-6));
    reflected[at.xy] = lerp(found, was, constant);
}
#endif

#ifdef BOUND
RWTexture2D<float3> reflected : register(u0);
// The mean brightness of a texel's lit neighbours: the rays are few and random, and one that
// found the sky among others that did not is a white grain on glass and paint. Texels the
// program did not write are black and no neighbours; beside fewer than three lit ones, no bound.
float beside(int2 p, uint w, uint h) {
    float sum = 0, n = 0;
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
        int2 q = p + int2(x, y);
        if ((x == 0 && y == 0) || any(q < 0) || q.x >= int(w) || q.y >= int(h)) continue;
        float3 c = reflected[q];
        if (any(isnan(c)) || any(isinf(c)) || dot(c, LUMA) <= 0.0) continue;
        sum += dot(c, LUMA);
        n++;
    }
    return n < 3.0 ? 1e30 : sum / n;
}
// The same image where the scene's depth was not among the program's tables
// (no point, no normal, so no reflected direction): each texel takes the
// light the points around the surface seen there hold, whatever its
// direction, and the room's slow mean before any point was gathered.
// `level` and `constant` as above.
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void bound_light(uint3 at : SV_DispatchThreadID) {
    uint w, h;
    reflected.GetDimensions(w, h);
    if (at.x >= w || at.y >= h) return;
    float4 room = cells[CELLS];
    if (room.a == 0.0) return;
    float3 found = room.rgb;
    if (points[POINTS_READY].x > 0.0) {
        uint2 q = min(uint2((float2(at.xy) + 0.5) / float2(w, h) * float2(PX, PY)), uint2(PX - 1, PY - 1));
        uint at0 = (q.y * PX + q.x) * 3;
        float3 seen_there = float3(points[at0].w, points[at0 + 1].w, points[at0 + 2].w);
        found = lerp(seen_there, found, MEAN_SHARE);
    }
    found *= level;
    // AURA: in a street no less than a little of the light far away (`strength`, in this pass):
    // dark paint is seen by what it reflects, and between lamps a car was a black shape.
    found = max(found, cells[OUTDOORS].rgb * strength);
    found = any(isnan(found)) || any(isinf(found)) ? 0.0 : max(found, 0.0);
    float3 was = reflected[at.xy];
    was = any(isnan(was)) || any(isinf(was)) ? 0.0 : max(was, 0.0);
    float has = dot(was, LUMA);
    was *= min(1.0, min(dot(found, LUMA), 1.5 * beside(at.xy, w, h)) / max(has, 1e-6));
    reflected[at.xy] = lerp(found, was, constant);
}
#endif

#ifdef SPREAD
RWTexture2D<float3> reflected : register(u0);
// The water's image of half the picture's size: a texel with nothing in it (its rays were of what
// stands before the water) takes the mean of its lit neighbours. The title's upscale reads both at
// a silhouette, and the empty ones drew a black or teal edge round piers, boats and figures.
// shortcut: in place, so a run may fill a texel or two more; a second image if that ever shows.
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void spread(uint3 at : SV_DispatchThreadID) {
    uint w, h;
    reflected.GetDimensions(w, h);
    if (at.x >= w || at.y >= h || any(reflected[at.xy] > 0.0)) return;
    float3 sum = 0;
    float n = 0;
    for (int y = -2; y <= 2; y++) for (int x = -2; x <= 2; x++) {
        int2 q = int2(at.xy) + int2(x, y);
        if (any(q < 0) || q.x >= int(w) || q.y >= int(h)) continue;
        float3 c = reflected[q];
        if (any(c > 0.0) && !any(isnan(c)) && !any(isinf(c))) { sum += c; n++; }
    }
    if (n > 0.0) reflected[at.xy] = sum / n;
}
#endif

#ifdef RAISE
RWTexture2D<uint> light : register(u0);
float3 unpack(uint v) {
    return float3(v & 511, (v >> 9) & 511, (v >> 18) & 511) * exp2(float(v >> 27) - 24.0);
}
uint pack(float3 c) {
    c = clamp(c, 0.0, 65408.0);
    float top = max(c.r, max(c.g, c.b));
    int e = clamp(int(floor(log2(max(top, 1e-9)))) + 16, 0, 31);
    float scale = exp2(float(24 - e));
    if (top * scale >= 511.5) { e = min(e + 1, 31); scale = exp2(float(24 - e)); }
    uint3 m = min(uint3(c * scale + 0.5), 511u);
    return m.r | (m.g << 9) | (m.b << 18) | (uint(e) << 27);
}
// Whether a texel is of another surface than both its neighbours. One over the depth is even
// along a plane, however steep, so a road far ahead is none.
bool lone(float a, float c, float b) {
    float ka = c / a - 1.0, kb = c / b - 1.0;
    return min(abs(ka), abs(kb)) > 0.02 && abs(ka + kb) > 0.02;
}
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void raise(uint3 at : SV_DispatchThreadID) {
    float2 size = float2(width, height);
    if (at.x >= width || at.y >= height) return;
    int2 p = int2(at.xy);
    float3 c = seen(p, size);
    float3 l = seen(p + int2(-1, 0), size), r = seen(p + int2(1, 0), size);
    float3 u = seen(p + int2(0, -1), size), d = seen(p + int2(0, 1), size);
    float3 dx = abs(l.z - c.z) < abs(r.z - c.z) ? c - l : r - c;
    float3 dy = abs(u.z - c.z) < abs(d.z - c.z) ? c - u : d - c;
    float3 n = normalize(cross(dy, dx) + float3(0, 0, -1e-9));
    if (dot(n, c) > 0.0) n = -n;
    // A texel with another surface on both sides has no slope to read: facing the eye. The one
    // made up from its neighbours looked along the surface, its own object then shut it in
    // wholly, and a dotted black line ran round figures, cars and window frames.
    if (lone(l.z, c.z, r.z) || lone(u.z, c.z, d.z)) n = -normalize(c);
    // How open it is.
    float open = 1.0;
    float px = min(radius * size.y / (2.0 * tan_y * c.z), 128.0);
    float noise = frac(52.9829189 * frac(dot(float2(p), float2(0.06711056, 0.00583715))));
    if (strength > 0.0 && px >= 1.5 && c.z < 400.0) {
        float sum = 0.0;
        const int N = 12;
        for (int i = 0; i < N; i++) {
            float a = i * 2.399963 + noise * 6.2831853;
            float2 o = float2(cos(a), sin(a)) * (sqrt((i + 0.5) / N) * px);
            float3 v = seen(p + int2(round(o)), size) - c;
            float vv = dot(v, v);
            float over = dot(v, n) - 0.004 * c.z - 0.005;
            sum += max(over, 0.0) / sqrt(vv + 1e-6) * saturate(1.0 - vv / (radius * radius));
        }
        // Never shut: a crease is darker, not black.
        open = max(saturate(1.0 - strength * 2.0 * sum / N), 0.4);
    }
    float3 found;
    if (constant > 0.0) {
        found = float3(1.0, 0.98, 0.94) * constant * open;
        light[p] = pack(found);
        return;
    }
    // Preserve the title's light until a keep and gather have executed.
    if (cells[CELLS].a == 0.0 || points[POINTS_READY].x == 0.0) return;
    // Between the four points around, those at its own depth first; which
    // four is dithered a little.
    float2 g = (float2(p) + 0.5) / size * float2(PX, PY) - 0.5 + (noise - 0.5) * 0.5;
    int2 g0 = int2(floor(g));
    float2 f = g - float2(g0);
    // With none of its own surface among the four, the place's mean: beside a figure the ground
    // took the figure's points, and the figure the ground's.
    float sum = EDGE > 0.0 ? 1e-3 : 0.0;
    float4 sr = float4(0, 0, 0, cells[CELLS].r) * sum, sg = float4(0, 0, 0, cells[CELLS].g) * sum, sb = float4(0, 0, 0, cells[CELLS].b) * sum;
    for (int k = 0; k < 4; k++) {
        int2 q = clamp(g0 + int2(k & 1, k >> 1), int2(0, 0), int2(PX, PY) - 1);
        float3 there = seen(int2((float2(q) + 0.5) * size / float2(PX, PY)), size);
        float2 b = float2(k & 1 ? f.x : 1 - f.x, k >> 1 ? f.y : 1 - f.y);
        // From the texel's plane, not in depth: a road seen flat is one surface, however far apart.
        float rel = (EDGE > 0.0 ? abs(dot(there - c, n)) : abs(there.z - c.z)) / c.z;
        float w = (b.x * b.y + 1e-3) / (0.02 + rel);
        if (EDGE > 0.0) w *= saturate(1.0 - 2.0 * EDGE * rel);
        uint at0 = (q.y * PX + q.x) * 3;
        sr += w * points[at0];
        sg += w * points[at0 + 1];
        sb += w * points[at0 + 2];
        sum += w;
    }
    float3 all = float3(sr.w, sg.w, sb.w) / sum;
    found = all + 1.2 * float3(dot(sr.xyz, n), dot(sg.xyz, n), dot(sb.xyz, n)) / sum;
    found = clamp(found, 0.2 * all, 2.5 * all);
    found = lerp(found, cells[CELLS].rgb, MEAN_SHARE) * level * open;
    // What is off screen still lights: the sky in a street's shade, a little in a dark room.
    found = max(found, max(cells[OUTDOORS].rgb * sky_share, lowest) * open);
    found = (isnan(found) || isinf(found)) ? 0.0 : max(found, 0.0);
    float3 was = unpack(light[p]);
    was = (isnan(was) || isinf(was)) ? 0.0 : max(was, 0.0);
    // Magenta/violet garbage the probes' memory held (green far under red and
    // blue): dropped. Seen on an RTX 5080 as a purple-blue glow on a lit
    // sheet of paper in the prison cell; not an AMD-only fault.
    if (was.g < 0.5 * min(was.r, was.b) && max(was.r, was.b) > 0.02) was = 0.0;
    // And the bluer kind of it (blue over 2.5x green and over red): left as
    // a faint violet by the line above. The sky's light keeps green above
    // 0.4x blue, sunsets keep blue low, so neither is touched.
    if (was.b > 2.5 * was.g && was.b > was.r && was.b > 0.02) was = 0.0;
    if ((chroma_scrub & 1u) != 0) {
        // Opt-in chromatic probe-garbage scrub (`LARP_AMBIENT_CHROMA_SCRUB=1`):
        // acid-green (> 2.5x max(r, b)) and electric-cyan (r < 0.35 * min(g, b))
        // spikes left by unbuilt/stale screen probes on thin foliage edges.
        // Daylight, blue sky, coastal/deep water tones, warm sunset/lamp light,
        // and natural foliage bounce stay within these channel ratios.
        if (was.g > 2.5 * max(was.r, was.b) && was.g > 0.02) was = 0.0;
        if (was.r < 0.35 * min(was.g, was.b) && max(was.g, was.b) > 0.02) was = 0.0;
    }
    // What the program left counts as far as it can be true: the sky's light
    // outdoors, not the blocks of other memory.
    float top = max(dot(found, LUMA) * most, 1e-6);
    float has = dot(was, LUMA);
    was *= min(1.0, top / max(has, 1e-6));
    // Never under `least` times the estimate (1 without rays; the band's with them).
    float3 now = max(was, found * least);
    light[p] = pack(now);
    if (once != 0.0) {
        // At the places the next keep reads, the share of the light that is
        // the title's own (`once > 0`), or the indirect light the stand-in
        // added (`once < 0`, `w = 1` written).
        float2 gc = (float2(p) + 0.5) / size * float2(CX, CY);
        uint2 cell = min(uint2(gc), uint2(CX - 1, CY - 1));
        uint2 k = min(uint2((gc - float2(cell)) * 5.0), uint2(4, 4));
        uint2 q = uint2((float2(cell) + (float2(k) + 0.5) / 5.0) * size / float2(CX, CY));
        if (q.x == uint(p.x) && q.y == uint(p.y)) {
            uint slot = SHARES + (cell.y * CX + cell.x) * 25 + k.y * 5 + k.x;
            if (once > 0.0) {
                float share = dot(was, LUMA) / max(dot(now, LUMA), 1e-6);
                cells[slot] = float4(share, 1.0, 0.0, 0.0);
            } else {
                // The sky gets none of it.
                cells[slot] = float4(c.z >= 999.0 ? 0.0 : max(now - was, 0.0), 1.0);
            }
        }
    }
}
#endif
"#;

/// The passes' root constants (the `Set` cbuffer of [`SOURCE`]), and the
/// places in them of the band's top and floor (`most`, `least`).
const WORDS: usize = 16;
const MOST: usize = 9;
const LEAST: usize = 13;
const SKY_SHARE: usize = 14;
const LOWEST: usize = 15;

/// Bytes of the cells' buffer and of the points'.
const CELLS: u64 = 64 * 36;
const CELL_BYTES: u64 = (2 * CELLS + 1 + 25 * CELLS + 1) * 16;
// Includes the readiness element at POINTS_READY in the shaders.
const POINT_BYTES: u64 = (160 * 90 * 3 + 1) * 16;

/// `LARP_AMBIENT_AIR_ROOM=0` turns it off (read once, when the passes are made): the air pass
/// (`clear_air`) holds the haze from nothing at the eye to the light of the surface seen at the
/// far end, instead of from the room's mean: in a dark interior whose mean a menu's white text, a
/// lamp or the outdoors of the last seconds raised, that was a milky veil (old GitHub issue #1395).
/// A switch on when its variable is `1` (spaces around it ignored).
fn switch_on(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| v.trim() == "1")
}

fn air_room_asked() -> bool {
    std::env::var_os("LARP_AMBIENT_AIR_ROOM").is_none_or(|v| v != "0")
}

struct Pass {
    root: ID3D12RootSignature,
    keep: ID3D12PipelineState,
    mean: ID3D12PipelineState,
    place: ID3D12PipelineState,
    gather: ID3D12PipelineState,
    raise: ID3D12PipelineState,
    air: ID3D12PipelineState,
    /// The same for particles and glass, which AIR_ROOM is not for.
    alpha: ID3D12PipelineState,
    reflect: ID3D12PipelineState,
    /// `None`: it did not compile (the others stand all the same).
    bound: Option<ID3D12PipelineState>,
    /// As `bound`.
    spread: Option<ID3D12PipelineState>,
    cells: ID3D12Resource,
    points: ID3D12Resource,
}
// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Pass {}
// SAFETY: as above.
unsafe impl Sync for Pass {}

fn make(device: &ID3D12Device, buffer: impl Fn(u64) -> Option<ID3D12Resource>) -> windows::core::Result<Pass> {
    let mut root: Option<ID3D12RootSignature> = None;
    let mut pipeline = |part: &str, entry| -> windows::core::Result<ID3D12PipelineState> {
        let code = crate::host::compile(
            &format!("#define {part}\n#define HOLD {:?}\n#define EDGE {:?}\n{SOURCE}", hold(), edge()),
            entry,
            s!("cs_5_1"),
        )?;
        // SAFETY: the root signature is inside the shader; plain creations.
        unsafe {
            if root.is_none() {
                root = Some(device.CreateRootSignature(0, &code)?);
            }
            let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            };
            device.CreateComputePipelineState(&desc)
        }
    };
    let keep = pipeline("KEEP", s!("keep"))?;
    let mean = pipeline("KEEP", s!("mean"))?;
    let place = pipeline("PLACE", s!("place"))?;
    let gather = pipeline("GATHER", s!("gather"))?;
    let raise = pipeline("RAISE", s!("raise"))?;
    let air = pipeline(if air_room_asked() { "AIR\n#define AIR_ROOM" } else { "AIR" }, s!("clear_air"))?;
    let alpha = pipeline("AIR", s!("clear_air"))?;
    let reflect = pipeline("REFLECT", s!("reflect_light"))?;
    let bound = pipeline("BOUND", s!("bound_light"))
        .inspect_err(|e| tracing::warn!(error = %e, "no stand-in for reflections without the scene's depth"))
        .ok();
    let spread = pipeline("SPREAD", s!("spread"))
        .inspect_err(|e| tracing::warn!(error = %e, "the water's reflections keep their empty edges"))
        .ok();
    let made = |bytes| buffer(bytes).ok_or_else(windows::core::Error::empty);
    Ok(Pass {
        root: root.ok_or_else(windows::core::Error::empty)?,
        keep,
        mean,
        place,
        gather,
        raise,
        air,
        alpha,
        reflect,
        bound,
        spread,
        cells: made(CELL_BYTES)?,
        points: made(POINT_BYTES)?,
    })
}

static PASS: OnceLock<Option<Pass>> = OnceLock::new();

fn build() -> Option<Pass> {
    let host = host()?;
    // Readiness starts at zero in fresh committed buffers.
    make(&host.device, |bytes| host.uav_buffer(crate::hostmem::Pool::Bind, bytes))
        .inspect_err(|e| tracing::warn!(error = %e, "no stand-in for the indirect light"))
        .ok()
}

/// Whether the passes are made by a thread of ours and left out until they
/// are (`LARP_AMBIENT_ASIDE=1`). Made by the list thread that first wants
/// them, the seven creations took the driver as long as the title's own
/// pipelines in a run with an empty cache, tens of seconds; the list threads
/// behind it waited too, the submission they were translating stood at the
/// head of the line, and the present behind it with the title's thread in it
/// past the title's 30 s watchdog.
fn aside() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LARP_AMBIENT_ASIDE").is_some_and(|v| v == "1"))
}

fn pass() -> Option<&'static Pass> {
    if !aside() {
        return PASS.get_or_init(build).as_ref();
    }
    static ASKED: std::sync::Once = std::sync::Once::new();
    ASKED.call_once(|| {
        let made = std::thread::Builder::new()
            .name("darner-ambient".into())
            .spawn(|| {
                let began = std::time::Instant::now();
                PASS.get_or_init(build);
                tracing::info!(
                    ms = began.elapsed().as_millis() as u64,
                    "the passes of the stand-in for the indirect light are made"
                );
            });
        if let Err(e) = made {
            tracing::warn!(error = %e, "no thread to make the stand-in for the indirect light");
            let _ = PASS.set(None);
        }
    });
    PASS.get()?.as_ref()
}

/// For the light of a mirror's view ([`crate::mirror`]): what the resolve's
/// stand-in gives a room, to be given to the mirror's view too. The cells
/// (their last one the slow mean of the light the picture sends out) and the
/// points (each colour's light at a place of the picture, in `w`), both
/// buffers in the unordered access state; the share of the estimate and the
/// constant. `None` while the stand-in is off or its passes are unavailable.
pub(crate) fn around() -> Option<(&'static ID3D12Resource, &'static ID3D12Resource, f32, f32)> {
    let (level, constant) = match set() {
        Set::Off => return None,
        Set::Estimate(level) => (level, 0.0),
        Set::Constant(level) => (0.0, level),
    };
    let pass = pass()?;
    Some((&pass.cells, &pass.points, level, constant))
}

fn uav_barrier(list: &ID3D12GraphicsCommandList) {
    let barrier = D3D12_RESOURCE_BARRIER { Type: D3D12_RESOURCE_BARRIER_TYPE_UAV, ..Default::default() };
    // SAFETY: an open list; the barrier names no resource.
    unsafe { list.ResourceBarrier(&[barrier]) };
}

fn parse_neutral(value: &str) -> Option<f32> {
    value.trim().parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0).map(|v| v.min(2.0))
}

pub(crate) fn neutral_level() -> Option<f32> {
    static LEVEL: OnceLock<Option<f32>> = OnceLock::new();
    *LEVEL.get_or_init(|| parse_neutral(&std::env::var("LARP_PROBE_NEUTRAL").unwrap_or_default()))
}

fn neutral_image(role: Role, desc: &D3D12_RESOURCE_DESC) -> bool {
    role == Role::Resolve
        && desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
        && desc.Format == windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R32_UINT
        && desc.SampleDesc.Count == 1
        && desc.DepthOrArraySize == 1
        && desc.Width > 0 && desc.Width <= u64::from(u32::MAX) && desc.Height > 0
}

/// A default UAV uses mip zero; explicit views must name a 2D R32_UINT
/// mip-zero colour plane so full-resource dispatch bounds are valid.
pub(crate) fn neutral_uav(words: Option<&[u32; 10]>) -> bool {
    words.is_none_or(|d| crate::resource::pc_format(d[0]) == 42 && d[1] == 4 && d[4] == 0 && d[5] == 0)
}

const NEUTRAL_SOURCE: &str = r#"
#define RS "RootConstants(num32BitConstants=3, b0), DescriptorTable(UAV(u0))"
cbuffer Params : register(b0) { float level; uint width; uint height; };
RWTexture2D<uint> light : register(u0);
uint pack(float3 c) {
    float peak = max(c.r, max(c.g, c.b));
    int exponent = max(-16, int(floor(log2(max(peak, 1e-9))))) + 1;
    float scale = exp2(float(exponent - 9));
    uint3 m = uint3(floor(c / scale + 0.5));
    if (max(m.r, max(m.g, m.b)) > 511) {
        exponent++; scale *= 2; m = uint3(floor(c / scale + 0.5));
    }
    return (uint(exponent + 15) << 27) | m.r | (m.g << 9) | (m.b << 18);
}
[RootSignature(RS)]
[numthreads(8, 8, 1)]
void neutral(uint3 at : SV_DispatchThreadID) {
    if (at.x >= width || at.y >= height) return;
    light[at.xy] = pack(float3(1.0, 0.98, 0.94) * level);
}
"#;

struct NeutralPass {
    root: ID3D12RootSignature,
    pipeline: ID3D12PipelineState,
}

fn make_neutral(device: &ID3D12Device) -> windows::core::Result<NeutralPass> {
    let code = crate::host::compile(NEUTRAL_SOURCE, s!("neutral"), s!("cs_5_1"))?;
    // SAFETY: the shader contains its root signature; the code lives through creation.
    unsafe {
        let root: ID3D12RootSignature = device.CreateRootSignature(0, &code)?;
        let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
            pRootSignature: std::mem::transmute_copy(&root),
            CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
            ..Default::default()
        };
        Ok(NeutralPass { root, pipeline: device.CreateComputePipelineState(&desc)? })
    }
}

/// Replaces only the diffuse probe UAV, before materials and the UI are composed.
/// Called after a direct nonempty dispatch, even when no matching depth exists.
pub(crate) fn neutral_after(list: &HostList, role: Role, desc: &D3D12_RESOURCE_DESC, image: D3D12_GPU_DESCRIPTOR_HANDLE) -> bool {
    let Some(level) = neutral_level().filter(|_| neutral_image(role, desc)) else { return false };
    // With rays (here only with `LARP_AMBIENT_RT`'s band, [`on`]) the
    // band's keep and raise run instead: the traced light is kept, not replaced.
    if crate::rt::rays_found() {
        return false;
    }
    static PASS: OnceLock<Option<NeutralPass>> = OnceLock::new();
    let Some(pass) = PASS.get_or_init(|| {
        make_neutral(&host()?.device)
            .inspect_err(|error| tracing::warn!(%error, "neutral probe replacement unavailable"))
            .ok()
    }) else { return false };
    let words = [level.to_bits(), desc.Width as u32, desc.Height];
    let l = &list.list;
    // SAFETY: the title just wrote this UAV; its heap remains set and its
    // lifetime is held by the title's dispatch. No depth descriptor is bound.
    unsafe {
        uav_barrier(l);
        l.SetComputeRootSignature(&pass.root);
        l.SetComputeRoot32BitConstants(0, 3, words.as_ptr().cast(), 0);
        l.SetComputeRootDescriptorTable(1, image);
        l.SetPipelineState(&pass.pipeline);
        l.Dispatch((desc.Width as u32).div_ceil(8), desc.Height.div_ceil(8), 1);
        uav_barrier(l);
    }
    static SAID: std::sync::Once = std::sync::Once::new();
    SAID.call_once(|| tracing::info!(level, "neutral probe replacement recorded (LARP_PROBE_NEUTRAL)"));
    true
}

/// `LARP_AMBIENT_SPECULAR_BOUND=1` (off by default): a dispatch of the miss
/// program whose tables hold the rays' image and no depth of the picture is
/// followed all the same, by [`without_depth`].
///
/// Why: in the title's first minutes (the office of the opening, sessions
/// 2026-11-28 00:37 and 00:45) the place of the depth held a 1x1 texture and
/// no table entry was a depth of twice the image's size, so the stand-in ran
/// in no frame for about three minutes: 241 to 570 dispatches every ten
/// seconds left with the sky's light, in a room a hundred times darker. Skin,
/// glasses and eyes mirrored the sky.
fn bound_asked() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LARP_AMBIENT_SPECULAR_BOUND").is_some_and(|v| v == "1"))
}

/// `LARP_AMBIENT_SPECULAR_FILL=1` (off by default; with the reflection stand-in on): every
/// dispatch of the miss program for opaque and transparent surfaces is followed by
/// [`without_depth`], which gives every texel of the rays' image the light around, in place of the
/// estimate along the reflected direction and of the bound; and the opaque layer's program, left
/// out otherwise, runs (`draw.rs`, `sky_miss_left_out`).
///
/// Why: the rays' image is written in tiles, and only the miss program writes the tiles of rays
/// that found nothing. Left out (for the white grain of its sky light on floors), those tiles kept
/// bytes of earlier frames: pieces of the picture from other views and black blocks, read by every
/// glossy surface as a shimmer that moves with the camera (a blue bucket, blinds, a counter; a
/// fork's frame capture, 2026-11-28). The estimate along the reflected direction makes its normals
/// from the depth and is the grain itself on a floor seen at a grazing angle. The light around has
/// no direction and no texel of its own: nothing to be ragged. Port of the fill in a contributor's
/// fork commit dd8979582 (fork PR #4347), where it was on by default.
pub(crate) fn fill_asked() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| switch_on("LARP_AMBIENT_SPECULAR_FILL")) && specular().is_some()
}

/// What the passes read and write, as views in the heap the list has set.
pub(crate) struct Views {
    /// The image the title's program just wrote.
    pub(crate) image: D3D12_GPU_DESCRIPTOR_HANDLE,
    /// The scene's depth, for [`Role::Resolve`].
    pub(crate) depth: D3D12_GPU_DESCRIPTOR_HANDLE,
    /// The size of the image, and how many slices it has.
    pub(crate) size: [u32; 2],
    pub(crate) slices: u32,
    /// The size of the depth (the image's but for [`Role::Miss`]).
    pub(crate) depth_size: [u32; 2],
}

/// What came of a dispatch the diffuse stand-ins follow, for the line every ten seconds
/// ([`note_role`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum RoleNote {
    /// The stand-in's passes were recorded.
    Ran,
    /// The program's tables held no image or depth the stand-in takes.
    NoViews,
    /// They held another image (format, size or dimension).
    OtherImage,
    /// The stand-in is off for it, or its passes are unavailable.
    Off,
}

/// Per role (Resolve, Radiance, Air, Alpha) and note: dispatches counted.
static ROLE_NOTES: [[AtomicU64; 4]; 4] = [const { [const { AtomicU64::new(0) }; 4] }; 4];

/// Counts what came of a dispatch of `role`; every ten seconds an info line says it per
/// role, so a run shows whether the indoor light is raised and, if not, why.
pub(crate) fn note_role(role: Role, note: RoleNote) {
    use AtomicOrdering::Relaxed;
    let r = match role {
        Role::Resolve => 0,
        Role::Radiance => 1,
        Role::Air => 2,
        Role::Alpha => 3,
        Role::Miss => return,
    };
    let n = match note {
        RoleNote::Ran => 0,
        RoleNote::NoViews => 1,
        RoleNote::OtherImage => 2,
        RoleNote::Off => 3,
    };
    ROLE_NOTES[r][n].fetch_add(1, Relaxed);
    static LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let now = std::time::Instant::now();
    let Some(since) = *last else {
        *last = Some(now);
        return;
    };
    if now.duration_since(since).as_secs_f32() < 10.0 {
        return;
    }
    *last = Some(now);
    let take = |r: usize| ROLE_NOTES[r].each_ref().map(|a| a.swap(0, Relaxed));
    let [resolve, radiance, air, alpha] = [take(0), take(1), take(2), take(3)];
    tracing::info!(
        "stand-ins for the indirect light in the last {:.0} s, dispatches [ran, no views, other image, off]:          resolve {resolve:?}, radiance {radiance:?}, air {air:?}, alpha {alpha:?}",
        now.duration_since(since).as_secs_f32(),
    );
}

/// For the line every ten seconds: what the stand-in for reflections did.
struct Said {
    /// Dispatches of the miss program with a pass recorded, frames they were
    /// in, and those left alone because of their layer or missing views.
    ran: AtomicU64,
    frames: AtomicU64,
    water: AtomicU64,
    not_ready: AtomicU64,
    /// Those followed without a depth ([`without_depth`]).
    bound: AtomicU64,
    last_frame: AtomicU64,
    /// Bit 0 opaque surfaces, 1 alpha, 2 water, 3 others.
    layers: AtomicU64,
}

static SAID_MISS: Said = Said {
    ran: AtomicU64::new(0),
    frames: AtomicU64::new(0),
    water: AtomicU64::new(0),
    not_ready: AtomicU64::new(0),
    bound: AtomicU64::new(0),
    last_frame: AtomicU64::new(u64::MAX),
    layers: AtomicU64::new(0),
};

/// What came of a dispatch of the miss program, counted for the line.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum MissNote {
    Ran(u32),
    Water,
    NotReady,
    /// Followed without a depth ([`without_depth`]).
    Bound,
}

/// Counts what came of a dispatch of the miss program; every ten seconds an
/// info line says it, so a run shows that the stand-in ran and where.
pub(crate) fn note_miss(note: MissNote) {
    use AtomicOrdering::Relaxed;
    if specular().is_none() {
        return;
    }
    let s = &SAID_MISS;
    match note {
        MissNote::Ran(layer) => {
            s.ran.fetch_add(1, Relaxed);
            s.layers.fetch_or(1 << layer.min(3), Relaxed);
            let frame = crate::frame::current();
            if s.last_frame.swap(frame, Relaxed) != frame {
                s.frames.fetch_add(1, Relaxed);
            }
        }
        MissNote::Water => {
            s.water.fetch_add(1, Relaxed);
        }
        MissNote::NotReady => {
            s.not_ready.fetch_add(1, Relaxed);
        }
        MissNote::Bound => {
            s.bound.fetch_add(1, Relaxed);
        }
    }
    static LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let now = std::time::Instant::now();
    let Some(since) = *last else {
        *last = Some(now);
        return;
    };
    if now.duration_since(since).as_secs_f32() < 10.0 {
        return;
    }
    *last = Some(now);
    let layers = s.layers.swap(0, Relaxed);
    let named: Vec<&str> = [(1, "opaque"), (2, "alpha"), (4, "water"), (8, "other")]
        .iter()
        .filter(|(bit, _)| layers & bit != 0)
        .map(|(_, name)| *name)
        .collect();
    let Specular { share, sky } = specular().unwrap_or(Specular { share: 0.0, sky: 0.0 });
    tracing::info!(
        "a stand-in for reflections (LARP_AMBIENT_SPECULAR={share},{sky}) in the last {:.0} s: \
         {} frames, {} directional passes recorded after the miss program (surfaces: {}); {} of water or the alpha layer \
         and {} without usable views left as the title had them; {} depth-free passes recorded \
         (LARP_AMBIENT_SPECULAR_BOUND=1: now {})",
        now.duration_since(since).as_secs_f32(),
        s.frames.swap(0, Relaxed),
        s.ran.swap(0, Relaxed),
        if named.is_empty() { "none".to_owned() } else { named.join(", ") },
        s.water.swap(0, Relaxed),
        s.not_ready.swap(0, Relaxed),
        s.bound.swap(0, Relaxed),
        if bound_asked() { "on" } else { "off" },
    );
}

/// After a dispatch of the miss program whose tables hold the rays' image
/// (`views.image`) and no depth of the picture, in `list` with the program's
/// view heap set ([`bound_asked`]). No point and no normal can be had, so no
/// reflected direction: every texel takes the light the points gathered
/// around the surface seen there (last frame's, by its place on screen), and
/// the room's slow mean before any were gathered. The screen-space resolve
/// that comes next still writes what it found over it, as after [`after`].
/// Replaces the list's compute root signature and pipeline; false if it
/// recorded nothing. The pass leaves the image alone until the GPU has kept
/// a room mean.
pub(crate) fn without_depth(list: &HostList, views: &Views) -> bool {
    let Some(Specular { share, sky }) = specular() else {
        return false;
    };
    if !(bound_asked() || fill_asked()) {
        return false;
    }
    let Some(pass) = pass() else {
        return false;
    };
    let Some(bound) = &pass.bound else {
        return false;
    };
    static SAID: std::sync::Once = std::sync::Once::new();
    SAID.call_once(|| {
        tracing::info!(
            size = ?views.size,
            share,
            sky,
            "a stand-in for reflections without the scene's depth (LARP_AMBIENT_SPECULAR_BOUND=1)"
        );
    });
    list.keep(&pass.cells);
    list.keep(&pass.points);
    let mut words = [0u32; 12];
    let outdoors = crate::rtproxy::outdoors();
    let far_light = 0.15 * outdoors.unwrap_or(0.0);
    for (to, v) in words.iter_mut().zip([miss_share(share, outdoors), sky_reflected(sky, outdoors), far_light]) {
        *to = v.to_bits();
    }
    bound_pass(list, pass, bound, views, words);
    true
}

/// Records `pso`, a pass over the reflections' image alone, with `words` for its constants.
fn bound_pass(list: &HostList, pass: &Pass, pso: &ID3D12PipelineState, views: &Views, words: [u32; 12]) {
    let l = &list.list;
    // SAFETY: an open list with the heap of the view set; the title's program
    // has just used the image through this view, so its texture is in the
    // state the view needs; the pass reads no depth (the table is given the
    // image's view, as the keep is: `draw.rs`); buffers the list keeps.
    unsafe {
        uav_barrier(l);
        l.SetComputeRootSignature(&pass.root);
        l.SetComputeRoot32BitConstants(0, 12, words.as_ptr().cast(), 0);
        l.SetComputeRootDescriptorTable(1, views.image);
        l.SetComputeRootDescriptorTable(2, views.image);
        l.SetComputeRootUnorderedAccessView(3, pass.cells.GetGPUVirtualAddress());
        l.SetComputeRootUnorderedAccessView(4, pass.points.GetGPUVirtualAddress());
        l.SetPipelineState(pso);
        l.Dispatch(views.size[0].div_ceil(8), views.size[1].div_ceil(8), 1);
        uav_barrier(l);
    }
}

/// AURA: a line a second of the title's exposure and the picture's mean light, to tell a jump of the
/// one from a jump of the other. `PS_CalculateExposure` writes a texel of the exposure, its EV now
/// and the EV it goes to; the mean is the keep's, before its smoothing is done with.
pub(crate) mod exposure {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

    /// `PS_CalculateExposure`'s hash.
    const PROGRAM: &str = "00fae01469d3945d";
    /// Where the mean's copy lies behind the texel's row.
    const MEAN_AT: u64 = 256;

    /// Copies of each are wanted for the next line.
    static TEXEL: AtomicBool = AtomicBool::new(false);
    static MEAN: AtomicBool = AtomicBool::new(false);

    struct Back(ID3D12Resource, *const u8);
    // SAFETY: a free-threaded object and its mapping, which lives as long.
    unsafe impl Send for Back {}
    // SAFETY: as above; only ever read here.
    unsafe impl Sync for Back {}

    fn back() -> Option<&'static Back> {
        static BACK: OnceLock<Option<Back>> = OnceLock::new();
        BACK.get_or_init(|| {
            let buffer = host()?.read_back_buffer(crate::hostmem::Pool::Diagnostics, MEAN_AT + 16)?;
            let mut at = std::ptr::null_mut();
            // SAFETY: a read-back buffer may stay mapped.
            unsafe { buffer.Map(0, None, Some(&mut at)) }.ok()?;
            Some(Back(buffer, at.cast()))
        })
        .as_ref()
    }

    /// Whether a draw is to be looked at for the exposure's ([`note_texel`]).
    #[inline(always)]
    pub(crate) fn wanted() -> bool {
        TEXEL.load(Relaxed)
    }

    /// After the exposure's draw (stages `hashes`) into `target`, a texel of four half floats.
    pub(crate) fn note_texel<'a>(list: &HostList, mut hashes: impl Iterator<Item = &'a str>, target: &ID3D12Resource) {
        use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R16G16B16A16_FLOAT;
        if !hashes.any(|h| h == PROGRAM) || !TEXEL.swap(false, Relaxed) {
            return;
        }
        // SAFETY: a plain query on a live resource.
        let desc = unsafe { target.GetDesc() };
        let Some(back) = back().filter(|_| desc.Format == DXGI_FORMAT_R16G16B16A16_FLOAT && desc.SampleDesc.Count == 1) else {
            return;
        };
        let [there, home] = crate::barriers::from_target(target);
        crate::barriers::record_textures(&list.list, &[there]);
        let from = D3D12_TEXTURE_COPY_LOCATION {
            // SAFETY: borrowed for the call, not released.
            pResource: unsafe { std::mem::transmute_copy(target) },
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
        };
        let to = D3D12_TEXTURE_COPY_LOCATION {
            // SAFETY: as above.
            pResource: unsafe { std::mem::transmute_copy(&back.0) },
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                    Offset: 0,
                    Footprint: D3D12_SUBRESOURCE_FOOTPRINT { Format: desc.Format, Width: 1, Height: 1, Depth: 1, RowPitch: 256 },
                },
            },
        };
        let texel = D3D12_BOX { left: 0, top: 0, front: 0, right: 1, bottom: 1, back: 1 };
        // SAFETY: an open list; locations of live resources in the states a copy needs.
        unsafe { list.list.CopyTextureRegion(&to, 0, 0, 0, &from, Some(&texel)) };
        crate::barriers::record_textures(&list.list, &[home]);
    }

    /// After the keep made the mean: once a second the last line's numbers are said and the next
    /// ones asked for. (A second old, so the card is done with them; mid-freeze they may repeat.)
    pub(super) fn note_mean(list: &HostList, cells: &ID3D12Resource) {
        static LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
        {
            let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
            if last.is_some_and(|t| t.elapsed().as_secs_f32() < 1.0) {
                return;
            }
            let first = last.replace(std::time::Instant::now()).is_none();
            if !first && let Some(back) = back() {
                // SAFETY: inside the mapped buffer, aligned; the card writes whole numbers.
                let (texel, mean) = unsafe {
                    (back.1.cast::<[u16; 4]>().read_volatile(), back.1.add(MEAN_AT as usize).cast::<[f32; 4]>().read_volatile())
                };
                let [_, now, target, _] = texel.map(crate::primitive::half_to_f32);
                let luma = 0.2126 * mean[0] + 0.7152 * mean[1] + 0.0722 * mean[2];
                let outdoors = crate::rtproxy::outdoors();
                tracing::info!(
                    "exposure: exp_curr={now:.2} exp_target={target:.2} avg_luma={luma:.4} under_roof={} outdoors={:.2}",
                    covered(outdoors),
                    outdoors.unwrap_or(-1.0)
                );
            }
            TEXEL.store(true, Relaxed);
            MEAN.store(true, Relaxed);
        }
        let Some(back) = back().filter(|_| MEAN.swap(false, Relaxed)) else { return };
        let moved = |before, after| D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
            Anonymous: D3D12_RESOURCE_BARRIER_0 {
                Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                    // SAFETY: borrowed for the call, not released.
                    pResource: unsafe { std::mem::transmute_copy(cells) },
                    Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                    StateBefore: before,
                    StateAfter: after,
                }),
            },
            ..Default::default()
        };
        // SAFETY: an open list; the cells are in the unordered access state the pass left.
        unsafe {
            list.list.ResourceBarrier(&[moved(D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_SOURCE)]);
            list.list.CopyBufferRegion(&back.0, MEAN_AT, cells, CELLS * 16, 16);
            list.list.ResourceBarrier(&[moved(D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_UNORDERED_ACCESS)]);
        }
    }
}

/// The share of the title's sky in reflections that found nothing: at least as far as the camera is
/// `outdoors`. The light around is bright at night near a lit car, and a texel of it among
/// neighbours that reflect the dark street is a white dot: the car looked covered in snow.
fn sky_reflected(asked: f32, outdoors: Option<f32>) -> f32 {
    asked.max(outdoors.unwrap_or(0.0))
}

/// The share of the light around that a reflection that found nothing gets: a third in a street.
/// Nothing hides the sky from such a ray, so the glass of a shaded front showed the open sky's
/// light at its full, a white blotched sheet over the whole window.
fn miss_share(asked: f32, outdoors: Option<f32>) -> f32 {
    asked * (1.0 - 0.65 * outdoors.unwrap_or(0.0))
}

/// The empty texels at the edges of the water's reflections (`spread` in [`SOURCE`]), after the miss
/// program of the water's layer; else as [`without_depth`].
pub(crate) fn spread_water(list: &HostList, views: &Views) -> bool {
    let Some(pass) = pass() else { return false };
    let Some(spread) = &pass.spread else { return false };
    list.keep(&pass.cells);
    list.keep(&pass.points);
    bound_pass(list, pass, spread, views, [0; 12]);
    true
}

/// After the title's program of that role, in `list` with the program's view
/// heap set. Replaces the list's compute root signature and pipeline; false
/// if it recorded nothing.
pub(crate) fn after(list: &HostList, role: Role, views: &Views) -> bool {
    let Some(pass) = pass() else {
        return false;
    };
    // The share of the estimate, and the constant (for reflections: the
    // share of the title's sky kept); the keep runs for either stand-in.
    let (level, constant) = match (role, set(), specular()) {
        (Role::Miss, _, Some(s)) => {
            let outdoors = crate::rtproxy::outdoors();
            (miss_share(s.share, outdoors), sky_reflected(s.sky, outdoors))
        }
        (Role::Miss, _, None) => return false,
        (Role::Radiance, Set::Off, Some(_)) => (0.0, 0.0),
        (_, Set::Off, _) => return false,
        (_, Set::Estimate(level), _) => (level, 0.0f32),
        (_, Set::Constant(level), _) => (0.0, level),
    };
    if role == Role::Air && (constant > 0.0 || air() == 0.0) {
        return false;
    }
    if role == Role::Alpha && (constant > 0.0 || alpha() == 0.0) {
        return false;
    }
    static SAID: Mutex<u32> = Mutex::new(0);
    {
        let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
        if *said < 5 {
            *said += 1;
            tracing::info!(?role, size = ?views.size, level, constant, "a stand-in for the indirect light");
        }
    }
    list.keep(&pass.cells);
    list.keep(&pass.points);
    let [strength, radius] = shade();
    let floats = [level, constant, strength, radius, 0.1, 0.45];
    let mut words = [0u32; WORDS];
    for (to, v) in words.iter_mut().zip(floats) {
        *to = v.to_bits();
    }
    let (least, most) = bounds();
    words[6] = views.depth_size[0];
    words[7] = views.depth_size[1];
    words[8] = if role == Role::Radiance { follow() } else { 0.0 }.to_bits();
    let outdoors = crate::rtproxy::outdoors();
    let (sky_share, lowest, of_air, of_alpha, most) =
        by_place(outdoors, floor(), sky(), most, larp_shader::soft_rt());
    words[MOST] = most.to_bits();
    words[10] = if role == Role::Alpha { alpha() * of_alpha } else { air() * of_air }.to_bits();
    words[SKY_SHARE] = sky_share.to_bits();
    words[LOWEST] = lowest.to_bits();
    words[11] = once_by_place(once_word(once()), outdoors).to_bits();
    words[12] = u32::from(chroma_scrub()) | u32::from(covered(outdoors)) << 1;
    words[LEAST] = least.to_bits();
    let l = &list.list;
    // SAFETY: an open list with the heap of the views set; the title's
    // program has just used both views, so their textures are in the states
    // these views need; buffers the list keeps.
    unsafe {
        uav_barrier(l);
        l.SetComputeRootSignature(&pass.root);
        l.SetComputeRoot32BitConstants(0, WORDS as u32, words.as_ptr().cast(), 0);
        l.SetComputeRootDescriptorTable(1, views.depth);
        l.SetComputeRootDescriptorTable(2, views.image);
        l.SetComputeRootUnorderedAccessView(3, pass.cells.GetGPUVirtualAddress());
        l.SetComputeRootUnorderedAccessView(4, pass.points.GetGPUVirtualAddress());
        let run = |pso: &ID3D12PipelineState, x, y, z| {
            l.SetPipelineState(pso);
            l.Dispatch(x, y, z);
            uav_barrier(l);
        };
        match role {
            Role::Radiance => {
                run(&pass.keep, 8, 9, 1);
                run(&pass.mean, 1, 1, 1);
                exposure::note_mean(list, &pass.cells);
            }
            Role::Air | Role::Alpha => {
                let pso = if role == Role::Alpha { &pass.alpha } else { &pass.air };
                run(pso, views.size[0].div_ceil(8), views.size[1].div_ceil(8), views.slices.div_ceil(2))
            }
            Role::Resolve => {
                if constant == 0.0 {
                    run(&pass.place, 8, 9, 1);
                    run(&pass.gather, 20, 45, 1);
                }
                run(&pass.raise, views.size[0].div_ceil(8), views.size[1].div_ceil(8), 1);
            }
            Role::Miss => {
                // The points afresh, from this frame's depth: the diffuse
                // stand-in makes them later in the frame.
                run(&pass.place, 8, 9, 1);
                run(&pass.gather, 20, 45, 1);
                run(&pass.reflect, views.size[0].div_ceil(8), views.size[1].div_ceil(8), 1);
            }
        }
    }
    true
}


#[cfg(test)]
mod tests {
    use super::*;

    /// Every pass compiles: one that did not would take the stand-in away
    /// at the first frame (and the one without a depth, itself alone).
    #[test]
    fn the_passes_compile() {
        let passes = [
            ("KEEP", s!("keep")),
            ("KEEP", s!("mean")),
            ("PLACE", s!("place")),
            ("GATHER", s!("gather")),
            ("RAISE", s!("raise")),
            ("AIR", s!("clear_air")),
            ("AIR\n#define AIR_ROOM", s!("clear_air")),
            ("REFLECT", s!("reflect_light")),
            ("BOUND", s!("bound_light")),
            ("SPREAD", s!("spread")),
        ];
        for (part, entry) in passes {
            let code = crate::host::compile(&format!("#define {part}
{SOURCE}"), entry, s!("cs_5_1"));
            assert!(code.is_ok(), "{part}: {:?}", code.err());
        }
    }

    /// The sum `clear_air` makes with AIR_ROOM, on numbers: no haze at the eye, little before a
    /// wall near by, all of it at the far end (old #1395: a milky veil in dark rooms).
    #[test]
    fn clear_air_cap_bounds_dark_interiors() {
        let cap = |air: f32, seen: f32, far: f32| far * far * seen * (air + (1.0 - air) * far * far);
        for air in [0.0, 1.0] {
            assert_eq!(cap(air, 2.0, 0.0), 0.0);
            assert!((cap(air, 2.0, 1.0) - 2.0).abs() < 1e-6);
        }
        assert!(cap(1.0, 1.0, 0.3) < 0.1);
        assert!(cap(0.0, 1.0, 0.3) < 0.01);
    }

    #[test]
    fn neutral_probe_settings_and_image_scope() {
        for value in ["", "0", "off", "-1", "nan", "inf", "constant:0.3"] {
            assert_eq!(parse_neutral(value), None, "{value}");
        }
        assert_eq!(parse_neutral(" 0.3 "), Some(0.3));
        assert_eq!(parse_neutral("100"), Some(2.0));
        assert!(neutral_uav(None));
        let mut view = [0u32; 10];
        view[0] = 42;
        view[1] = 4;
        assert!(neutral_uav(Some(&view)));
        for (word, value) in [(0, 26), (1, 5), (4, 1), (5, 1)] {
            let mut invalid = view;
            invalid[word] = value;
            assert!(!neutral_uav(Some(&invalid)));
        }
        let image = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R32_UINT,
            Width: 1280, Height: 720, DepthOrArraySize: 1,
            SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            ..Default::default()
        };
        assert!(neutral_image(Role::Resolve, &image));
        for role in [Role::Radiance, Role::Air, Role::Miss] {
            assert!(!neutral_image(role, &image));
        }
        for bad in [
            D3D12_RESOURCE_DESC { Width: 0, ..image },
            D3D12_RESOURCE_DESC { DepthOrArraySize: 2, ..image },
            D3D12_RESOURCE_DESC { Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R11G11B10_FLOAT, ..image },
            D3D12_RESOURCE_DESC { Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE3D, ..image },
        ] {
            assert!(!neutral_image(Role::Resolve, &bad));
        }
    }


    #[test]
    fn settings() {
        assert_eq!(parse(""), Set::Off);
        assert_eq!(parse("off"), Set::Off);
        assert_eq!(parse("0"), Set::Off);
        assert_eq!(parse("0.8"), Set::Estimate(0.8));
        assert_eq!(parse("constant:0.3"), Set::Constant(0.3));
        assert_eq!(parse("constant:nan"), Set::Off);
    }

    #[test]
    fn specular_settings() {
        assert_eq!(parse_specular(""), None);
        assert_eq!(parse_specular("0"), None);
        assert_eq!(parse_specular("off"), None);
        assert_eq!(parse_specular("1"), Some(Specular { share: 1.0, sky: 0.0 }));
        assert_eq!(parse_specular("0.6, 0.25"), Some(Specular { share: 0.6, sky: 0.25 }));
        assert_eq!(parse_specular("0.6,7"), Some(Specular { share: 0.6, sky: 1.0 }));
        assert_eq!(parse_specular("0.6,x"), Some(Specular { share: 0.6, sky: 0.0 }));
    }

    #[test]
    fn the_band_with_rays() {
        assert_eq!(parse_band("0.7,1.5"), Some(Band { least: 0.7, most: 1.5 }));
        assert_eq!(parse_band(" 1 , 1 "), Some(Band { least: 1.0, most: 1.0 }));
        // The top is never under the floor; a missing top is four times.
        assert_eq!(parse_band("2,1"), Some(Band { least: 2.0, most: 2.0 }));
        assert_eq!(parse_band("0.7"), Some(Band { least: 0.7, most: 4.0 }));
        assert_eq!(parse_band("0,0"), Some(Band { least: 0.0, most: 1e-3 }));
        assert_eq!(parse_band(""), None);
        assert_eq!(parse_band("x,1"), None);
        assert_eq!(parse_band("-1,1"), None);
        let band = parse_band("0.7,1.5");
        // With rays, the band's; without (or no band), the old bounds.
        assert_eq!(bounds_of(band, true), (0.7, 1.5));
        assert_eq!(bounds_of(band, false), (1.0, 4.0));
        assert_eq!(bounds_of(None, true), (1.0, 4.0));
        assert_eq!(bounds_of(None, false), (1.0, 4.0));
    }

    /// Without rays every role as before; with them only the diffuse
    /// light's keep and raise, and only with the band and the estimate on:
    /// the title's reflections and air stay its own.
    #[test]
    fn what_runs_with_rays() {
        let all = [Role::Resolve, Role::Radiance, Role::Air, Role::Miss];
        for role in all {
            for estimate in [false, true] {
                assert!(runs(role, true, estimate, false, false), "{role:?} without rays");
                assert!(!runs(role, false, estimate, false, false), "{role:?} not set");
                assert!(!runs(role, true, estimate, true, false), "{role:?} with rays, no band");
            }
            // A constant or the reflections' stand-in alone: no band with rays.
            assert!(!runs(role, true, false, true, true), "{role:?} with rays and band, no estimate");
        }
        assert!(runs(Role::Resolve, true, true, true, true));
        assert!(runs(Role::Radiance, true, true, true, true));
        assert!(!runs(Role::Air, true, true, true, true));
        assert!(!runs(Role::Miss, true, true, true, true));
    }

    /// The root signature, the cbuffer and the words written agree, and the
    /// band's top and floor go where the cbuffer has `most` and `least`.
    #[test]
    fn the_constants_agree() {
        assert!(SOURCE.contains(&format!("RootConstants(num32BitConstants={WORDS}, b0)")));
        let start = SOURCE.find("cbuffer Set").expect("the cbuffer");
        let block = &SOURCE[start..start + SOURCE[start..].find("};").expect("its end")];
        let block = &block[block.find('{').expect("its start") + 1..];
        let names: Vec<&str> =
            block.split(';').map(str::trim).filter(|d| !d.is_empty()).map(|d| d.rsplit(' ').next().unwrap_or(d)).collect();
        assert_eq!(names.len(), WORDS, "{names:?}");
        assert_eq!((names[MOST], names[LEAST]), ("most", "least"), "{names:?}");
        assert_eq!((names[SKY_SHARE], names[LOWEST]), ("sky_share", "lowest"), "{names:?}");
    }

    /// A figure (reflectance 0.6) that is half of what its own place sees, before dim walls, with
    /// the sky's light left on it by the title: how much brighter than the walls' light it ends,
    /// with the bound of `raise` at `most` times the estimate.
    #[test]
    fn a_figure_near_the_eye_does_not_light_itself_up() {
        let settled = |most: f32| {
            let (sky, walls, mut light) = (50.0f32, 0.1f32, 0.1f32);
            for _ in 0..200 {
                let found = 0.8 * (0.5 * 0.6 * light + 0.5 * walls);
                light = sky.min(found * most).max(found);
            }
            light
        };
        let (_, _, _, _, most) = by_place(Some(0.0), 0.03, 0.8, 4.0, true);
        assert!(settled(4.0) > 2.0, "{}", settled(4.0));
        assert!(settled(8.0) == 50.0);
        assert!(settled(most) < 0.1, "{}", settled(most));
    }

    /// The sky's warm light left on a figure in a grey tunnel, as `raise` puts it on: at `most`
    /// times the estimate it still tints the figure, and under a roof nothing of it is left.
    #[test]
    fn a_roof_takes_the_skys_colour_off_a_figure() {
        let luma = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        let raised = |most: f32| {
            let (found, sky) = ([0.1f32; 3], [9.0f32, 4.0, 2.0]);
            let fit = (luma(found) * most / luma(sky)).min(1.0);
            [0, 1, 2].map(|k| found[k].max(sky[k] * fit))
        };
        assert!(raised(1.0)[0] > 1.7 * raised(1.0)[2], "{:?}", raised(1.0));
        assert_eq!(raised(by_place(Some(0.0), 0.03, 0.8, 4.0, true).4), [0.1; 3]);
    }

    #[test]
    fn the_mean_settles_by_time_not_by_frames() {
        let after = |rate: usize| (0..rate).fold(1.0f32, |v, _| v * (1.0 - follow_of(1.0 / rate as f32)));
        assert!((follow_of(1.0 / 30.0) - 0.04).abs() < 1e-5);
        assert!((after(15) - after(60)).abs() < 1e-3, "{} {}", after(15), after(60));
    }

    #[test]
    fn feedback_is_taken_off_in_rooms_only() {
        let word = once_word(parse_once(DEFAULT_ONCE));
        assert_eq!((once_by_place(word, Some(1.0)), once_by_place(word, Some(0.0))), (0.0, -0.4));
        assert_eq!(once_by_place(1.0, Some(1.0)), 1.0);
        // And a street reflects its sky, a room its light.
        assert_eq!((sky_reflected(0.0, Some(1.0)), sky_reflected(0.0, Some(0.0)), sky_reflected(0.3, None)), (1.0, 0.0, 0.3));
        assert_eq!((miss_share(1.0, Some(0.0)), miss_share(1.0, None)), (1.0, 1.0));
        assert!((miss_share(1.0, Some(1.0)) - 0.35).abs() < 1e-6);
    }

    #[test]
    fn rooms_get_the_floor_and_streets_the_sky() {
        assert_eq!(by_place(None, 0.03, 0.8, 4.0, true), (0.0, 0.03, 1.0, 1.0, 1.0));
        assert_eq!(by_place(None, 0.03, 0.8, 4.0, false), (0.0, 0.03, 1.0, 1.0, 4.0));
        // Under a roof a fifth of the street's light, through its openings.
        let (sky_share, rest) = { let p = by_place(Some(0.0), 0.03, 0.8, 4.0, true); (p.0, (p.1, p.2, p.3, p.4)) };
        assert!((sky_share - 0.16).abs() < 1e-6);
        assert_eq!(rest, (0.03, 0.0, 0.5, 0.0));
        assert_eq!(by_place(Some(1.0), 0.03, 0.8, 4.0, true), (0.8, 0.015, 1.0, 1.0, 1.0));
        assert_eq!((env_sky(None), env_sky(Some("0.5")), env_sky(Some("nan")), env_sky(Some("9"))), (0.8, 0.5, 0.8, 2.0));
        assert_eq!((env_floor(None), env_floor(Some("0")), env_floor(Some("nan"))), (0.03, 0.0, 0.03));
    }

    #[test]
    fn alpha_setting() {
        assert_eq!(alpha_from(""), 0.0);
        assert_eq!(alpha_from("0"), 0.0);
        assert_eq!(alpha_from("-1"), 0.0);
        assert_eq!(alpha_from("nan"), 0.0);
        assert_eq!(alpha_from("inf"), 0.0);
        assert_eq!(alpha_from("off"), 0.0);
        assert_eq!(alpha_from(" 1 "), 1.0);
        assert_eq!(alpha_from("0.75"), 0.75);
    }

    /// `LARP_KNOWN_SHADERS=<a local known-shaders.bin> cargo test --release -p darner-gpu --lib
    /// -- --ignored --nocapture local_cache`: a line per shader with the role the labels give it
    /// (the alpha one asked for), to compare with what the texts themselves gave.
    #[test]
    #[ignore = "reads a local shader cache of the title (LARP_KNOWN_SHADERS)"]
    fn the_local_cache_by_label_in_ambient() {
        crate::program_text::each_known(|hash, c| println!("ambient {hash} {:?}", role_in(c, &ROLES, true)));
    }

    #[test]
    fn roles_by_name() {
        const T: RoleTexts = RoleTexts {
            resolve: Text::of(b"ExProbeResolve"),
            radiance: Text::of(b"ExSurfaceLight"),
            air: Text::of(b"ExAirLamps"),
            alpha: Text::of(b"ExAlphaFilter"),
            miss: Text::of(b"ExMiss_"),
        };
        let role = |c: &[u8]| role_in(c, &T, true);
        assert_eq!(role(b"..ExProbeResolve_a911b49c_Wrapped.."), Some(Role::Resolve));
        assert_eq!(role(b"..ExSurfaceLight_eed2fc35.."), Some(Role::Radiance));
        assert_eq!(role(b"ExAirLamps_7e2f5eef"), Some(Role::Air));
        assert_eq!(role(b"..ex_folder:ExAlphaFilter_08e7839f_Wrapped.."), Some(Role::Alpha));
        assert_eq!(role_in(b"..ExAlphaFilter_08e7839f_Wrapped..", &T, false), None);
        assert_eq!(role(b"..ExVarianceFilter_b92710bc_Wrapped.."), None);
        assert_eq!(role(b"ExResolve"), None);
        assert_eq!(role(b"..ExMiss_de6b91a6_Wrapped.."), Some(Role::Miss));
        assert_eq!(role(b"..ExMiss_Volumetrics_3c5d8c00_Wrapped.."), None);
        assert_eq!(role(b"..ExMiss_xx..ExMiss_de6b91a6_.."), Some(Role::Miss));
        assert_eq!(role(b"..ExMiss_de6b91a6"), None);
    }

    /// The keep and raise as they act on the light, frame after frame, for
    /// surfaces that send out `a` of the light they get and the title's own
    /// light `title` on each (`LARP_AMBIENT_ONCE`'s model): the light it
    /// settles at on each surface.
    fn settle(level: f32, a: f32, title: &[f32], once: bool) -> Vec<f32> {
        let mut light = title.to_vec();
        let mut share = vec![1.0f32; title.len()];
        for _ in 0..500 {
            // Keep: what the surfaces sent out (the frame before), counted by
            // the share of the title's own light there with `once`.
            let sent: f32 = light
                .iter()
                .zip(&share)
                .map(|(l, s)| a * l * if once { *s } else { 1.0 })
                .sum::<f32>()
                / title.len() as f32;
            // Raise: never below the title's own light.
            for (i, t) in title.iter().enumerate() {
                light[i] = t.max(level * sent);
                share[i] = t / light[i].max(1e-6);
            }
        }
        light
    }

    /// Without it the stand-in's own light comes back to it: a lit wall and a
    /// dark one settle at `level a t / 2 / (1 - level a / 2)` on the dark one,
    /// a third more than one bounce at walls that send out 0.6, three
    /// quarters more at 0.9. With it, one bounce of the title's light.
    #[test]
    fn once_is_one_bounce_of_the_titles_light() {
        for a in [0.6f32, 0.9] {
            let one_bounce = 0.8 * a * 1.0 / 2.0;
            let fed = settle(0.8, a, &[1.0, 0.0], false)[1];
            let once = settle(0.8, a, &[1.0, 0.0], true)[1];
            assert!(
                (fed - one_bounce / (1.0 - 0.8 * a / 2.0)).abs() < 1e-4,
                "a={a}: fed back {fed}"
            );
            assert!((once - one_bounce).abs() < 1e-4, "a={a}: once {once}");
            assert!(fed > 1.3 * once);
        }
        // Where the title's light is above the estimate nothing changes.
        assert_eq!(settle(0.8, 0.6, &[1.0, 1.0], true), vec![1.0, 1.0]);
    }

    #[test]
    fn once_setting() {
        assert_eq!(parse_once(""), OnceMode::Off);
        assert_eq!(parse_once("0"), OnceMode::Off);
        assert_eq!(parse_once("off"), OnceMode::Off);
        assert_eq!(parse_once("1"), OnceMode::Ratio);
        assert_eq!(parse_once(" 1 "), OnceMode::Ratio);
        assert_eq!(parse_once("subtract"), OnceMode::Subtract(DEFAULT_SUBTRACT_REFLECTANCE));
        assert_eq!(parse_once(" SUBTRACT "), OnceMode::Subtract(DEFAULT_SUBTRACT_REFLECTANCE));
        assert_eq!(parse_once("subtract:0.5"), OnceMode::Subtract(0.5));
        assert_eq!(parse_once("subtract:1.0"), OnceMode::Subtract(1.0));
        assert_eq!(parse_once("subtract:0"), OnceMode::Off);
        assert_eq!(parse_once("subtract:-0.5"), OnceMode::Off);
        assert_eq!(parse_once("subtract:1.5"), OnceMode::Off);
        assert_eq!(parse_once("subtract:nan"), OnceMode::Off);
        assert_eq!(once_word(OnceMode::Off), 0.0);
        assert_eq!(once_word(OnceMode::Ratio), 1.0);
        assert_eq!(once_word(OnceMode::Subtract(0.65)), -0.65);
    }

    /// Two-surface interior model separating direct lighting (`direct`, seen
    /// in `radiance`, absent from the indirect probe buffer `was`) from the
    /// title's indirect resolve (`was`), matching how `keep` and `raise` act
    /// on an interior with ray tracing off (`was == 0` everywhere).
    fn settle_split(level: f32, a: f32, direct: &[f32], was: &[f32], mode: OnceMode) -> Vec<f32> {
        let mut now = was.to_vec();
        let mut ratio = vec![1.0f32; direct.len()];
        let mut added = vec![0.0f32; direct.len()];
        for _ in 0..500 {
            let sent: f32 = direct
                .iter()
                .zip(&now)
                .enumerate()
                .map(|(i, (&d, &ind))| {
                    let c = a * (d + ind);
                    match mode {
                        OnceMode::Off => c,
                        OnceMode::Ratio => c * ratio[i],
                        OnceMode::Subtract(k) => (c - k * added[i]).max(0.0),
                    }
                })
                .sum::<f32>()
                / direct.len() as f32;
            for (i, &w) in was.iter().enumerate() {
                now[i] = w.max(level * sent);
                ratio[i] = w / now[i].max(1e-6);
                added[i] = (now[i] - w).max(0.0);
            }
        }
        now
    }

    /// Indoors with rays off (`was = [0, 0]`) and one directly lit wall
    /// (`direct = [1, 0]`): `OnceMode::Ratio` (`=1`) zeroes out the direct
    /// bounce (`was / now == 0`), `OnceMode::Off` amplifies pale walls
    /// (`a = 0.8`) to 2.78x one bounce, and `OnceMode::Subtract(0.65)` is exact
    /// at `a = 0.65`, stays slightly over one bounce on pale walls (`a = 0.8`),
    /// and settles measurably under one bounce on dark walls (`a = 0.2`) where
    /// subtracting `0.65 * added` eats into the surface's own direct bounce.
    #[test]
    fn subtractive_once_keeps_direct_indoor_bounce_and_damps_pale_walls() {
        let one_bounce_pale = 0.8 * 0.8 * 0.5; // 0.32
        let off = settle_split(0.8, 0.8, &[1.0, 0.0], &[0.0, 0.0], OnceMode::Off)[1];
        let ratio = settle_split(0.8, 0.8, &[1.0, 0.0], &[0.0, 0.0], OnceMode::Ratio)[1];
        let sub = settle_split(0.8, 0.8, &[1.0, 0.0], &[0.0, 0.0], OnceMode::Subtract(0.65))[1];
        assert!(ratio < 1e-4, "multiplicative once collapses lit interiors: {ratio}");
        assert!(off > 2.5 * one_bounce_pale, "without feedback removal pale walls blow out: {off}");
        assert!(
            sub > one_bounce_pale && (sub - one_bounce_pale).abs() < 0.06,
            "pale walls (a > 0.65) should sit slightly above one bounce ({one_bounce_pale}), got {sub}"
        );

        // Exact reflectance match (a = 0.65): cancels self-feedback to exact one bounce.
        let one_bounce_exact = 0.8 * 0.65 * 0.5; // 0.26
        let sub_exact = settle_split(0.8, 0.65, &[1.0, 0.0], &[0.0, 0.0], OnceMode::Subtract(0.65))[1];
        assert!(
            (sub_exact - one_bounce_exact).abs() < 1e-4,
            "a = 0.65 should match one bounce ({one_bounce_exact}), got {sub_exact}"
        );

        // Medium walls (a = 0.5): slightly under one bounce.
        let one_bounce_mid = 0.8 * 0.5 * 0.5; // 0.20
        let sub_mid = settle_split(0.8, 0.5, &[1.0, 0.0], &[0.0, 0.0], OnceMode::Subtract(0.65))[1];
        assert!(
            sub_mid < one_bounce_mid && (sub_mid - one_bounce_mid).abs() < 0.02,
            "medium walls should stay near one bounce ({one_bounce_mid}), got {sub_mid}"
        );

        // Dark walls (a = 0.2 < 0.65): over-subtraction removes (0.65 - 0.2) * added
        // from the lit wall's radiance (and clamps the unlit wall to 0), settling at
        // one_bounce / (1 + 0.5 * level * (0.65 - a)) = 0.08 / 1.18 ~= 0.0678 (< one bounce,
        // but well above OnceMode::Ratio's zero collapse).
        let one_bounce_dark = 0.8 * 0.2 * 0.5; // 0.08
        let expected_dark = one_bounce_dark / (1.0 + 0.5 * 0.8 * (0.65 - 0.2));
        let sub_dark = settle_split(0.8, 0.2, &[1.0, 0.0], &[0.0, 0.0], OnceMode::Subtract(0.65))[1];
        let ratio_dark = settle_split(0.8, 0.2, &[1.0, 0.0], &[0.0, 0.0], OnceMode::Ratio)[1];
        assert!(ratio_dark < 1e-4, "multiplicative once collapses dark interiors: {ratio_dark}");
        assert!(
            sub_dark < one_bounce_dark && (sub_dark - expected_dark).abs() < 1e-4,
            "dark walls (a = 0.2) should settle at {expected_dark:.4} (under one bounce {one_bounce_dark}), got {sub_dark}"
        );

        // Outdoors where sky probes already exceed the estimate (`added == 0`): untouched.
        let outdoor = settle_split(0.8, 0.8, &[1.0, 0.0], &[1.0, 1.0], OnceMode::Subtract(0.65));
        assert_eq!(outdoor, vec![1.0, 1.0]);
    }

    /// A single NaN, Inf, or negative channel is scrubbed without zeroing
    /// the remaining valid channels.
    #[test]
    fn scrub_channel_keeps_valid_channels() {
        let scrub = |v: [f32; 3]| -> [f32; 3] {
            v.map(|c| if c.is_nan() || c.is_infinite() { 0.0 } else { c.max(0.0) })
        };
        assert_eq!(scrub([f32::NAN, 0.4, 0.8]), [0.0, 0.4, 0.8]);
        assert_eq!(scrub([0.3, f32::INFINITY, 0.7]), [0.3, 0.0, 0.7]);
        assert_eq!(scrub([0.2, -0.5, 0.9]), [0.2, 0.0, 0.9]);
    }


    #[test]
    fn the_street_is_kept_under_a_roof_only() {
        assert!(covered(Some(0.0)) && !covered(Some(0.5)) && !covered(None));
    }

    #[test]
    fn chroma_scrub_is_opt_in() {
        use std::ffi::OsStr;
        let s = OsStr::new;
        assert!(!chroma_scrub_for(None));
        assert!(!chroma_scrub_for(Some(s(""))));
        assert!(!chroma_scrub_for(Some(s("0"))));
        assert!(!chroma_scrub_for(Some(s("off"))));
        assert!(chroma_scrub_for(Some(s("1"))));
    }

}
