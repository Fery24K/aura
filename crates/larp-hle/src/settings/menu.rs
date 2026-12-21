//! F10 owns input until the closing press has been handed back to GameInput.
//! Keyboard, pad and pointer all operate on the same selected catalog item.

mod catalog;
mod change;
mod controls;
mod framegen;
mod input;
mod mouse;
pub(crate) mod pointer;
mod share;
mod view;

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use larp_gpu::overlay;
use larp_overlay::{SettingsView, settings::{Status, Target}};

use super::{Opt, State};
use catalog::{Item, Tab};
use controls::Id;
pub use input::{input, input_with_keys};
pub(crate) use input::{input_with_pad_ids, suspend};

/// The menu's actions, as bits of what is held.
pub const UP: u32 = 1;
pub const DOWN: u32 = 2;
pub const LEFT: u32 = 4;
pub const RIGHT: u32 = 8;
pub const CONFIRM: u32 = 0x10;
pub const BACK: u32 = 0x20;
pub const PREV_PAGE: u32 = 0x40;
pub const NEXT_PAGE: u32 = 0x80;
pub const TOGGLE: u32 = 0x100;
/// F7 switches the `first_person` option even when the menu is closed.
pub const FIRST_PERSON: u32 = 0x200;
/// Keep each host slot and the selected HID input distinct from Escape
/// until we compute navigation edges. Only the closing sources get a hold.
pub(crate) const PAD_BACK: u32 = 0x400;
pub(crate) const BACK_PADS: usize = 5;
pub(crate) const SCRIPT_BACK: u32 = PAD_BACK << BACK_PADS;
pub(crate) const RESET: u32 = SCRIPT_BACK << 1;
const BACK_SOURCES: u32 = BACK | SCRIPT_BACK | (((1 << BACK_PADS) - 1) * PAD_BACK);

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct BackPads {
    pub held: u32,
    pub ids: [u64; BACK_PADS],
}

const DIRECTIONS: u32 = UP | DOWN | LEFT | RIGHT;
/// A direction held repeats after this, then this often.
const REPEAT_AFTER: Duration = Duration::from_millis(350);
const REPEAT_EVERY: Duration = Duration::from_millis(90);
/// Bound the wait for neutral input after closing (#1078, @oVolkra's #1118).
const SWALLOW_MAX: Duration = Duration::from_secs(2);

#[derive(Debug, Default)]
struct Rebind {
    control_idx: usize,
    /// Wait for the Enter/A press that started rebinding to be released first.
    wait_release: bool,
    /// A key already down when capture starts is not the player's next press.
    ignored: Vec<u8>,
    /// Bind a standalone Alt on release, once we know it wasn't Alt+Enter.
    pending_alt: Option<u8>,
}

struct CloseHold {
    /// Only closing buttons held continuously since close can outlast the deadline.
    sources: u32,
    deadline: Instant,
}

#[derive(Clone, Copy, Default)]
struct Position {
    item: Option<Item>,
    /// The first row shown.
    top: usize,
}

struct Pending {
    item: Item,
    // Always the underlying choice, even if its place in the list changes.
    index: usize,
    due: Instant,
}

#[derive(Default)]
pub(super) struct Menu {
    open: bool,
    page: usize,
    positions: [Position; Tab::ALL.len()],
    pending: Option<Pending>,
    /// Enter opened the selected row's choices: Left/Right pick, Enter saves, Escape drops.
    editing: bool,
    rebind: Option<Rebind>,
    armed: bool,
    held: u32,
    back_ids: [u64; BACK_PADS],
    repeat: Option<(u32, Instant)>,
    swallow: Option<CloseHold>,
    status: Option<Status>,
    // The same rows as the picture under the pointer.
    items: Vec<Item>,
    shown: Option<SettingsView>,
    reveal: bool,
    sampled: Option<Instant>,
    /// How each frame generator stands, sampled every half second.
    frame_gen: larp_gpu::dlssfg::Live,
}

impl Menu {
    #[cfg(test)]
    pub(super) fn selected_key(&self) -> Option<&'static str> {
        match self.selected() {
            Some(Item::Option(key)) => Some(key),
            _ => None,
        }
    }

    fn selected(&self) -> Option<Item> {
        self.positions[self.page].item
    }

    fn shown_index(&self, item: Item) -> Option<usize> {
        self.pending.as_ref().filter(|p| p.item == item).map(|p| p.index)
    }

    fn report(&mut self, result: Result<(), String>, success: &str) {
        self.status = Some(match result {
            Ok(()) => Status { text: success.into(), problem: false },
            Err(text) => Status { text, problem: true },
        });
    }

    fn leave(&mut self) {
        self.status = None;
        self.armed = false;
        self.editing = false;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Action {
    Select(Item),
    Tab(usize),
    Step(i32),
    Press,
    Open,
    Confirm,
    Cancel,
    Reset,
    Scroll(usize),
    Close(u32),
}

fn act(s: &mut State, action: Action, now: Instant) -> bool {
    match action {
        Action::Close(sources) => {
            change::flush(s);
            input::close(s, sources, now);
        }
        Action::Tab(page) => {
            if s.menu.page == page {
                return false;
            }
            s.menu.leave();
            if !change::flush(s) {
                return true;
            }
            s.menu.page = page;
        }
        Action::Select(item) => {
            if s.menu.selected() == Some(item) {
                return false;
            }
            s.menu.leave();
            if !change::flush(s) {
                return true;
            }
            s.menu.positions[s.menu.page].item = Some(item);
        }
        Action::Scroll(top) => {
            let before = std::mem::replace(&mut s.menu.positions[s.menu.page].top, top);
            return before != top;
        }
        Action::Confirm => {
            s.menu.editing = false;
            s.menu.status = None;
            change::flush(s);
        }
        Action::Cancel => {
            s.menu.editing = false;
            s.menu.status = None;
            change::drop_pending(s);
        }
        Action::Open => {
            let Some(item) = s.menu.selected() else { return false };
            if let Item::Control(id) = item && (controls::fixed(id).is_some() || controls::active().is_err()) {
                return change::edit(s, item, Action::Press, now);
            }
            s.menu.editing = true;
            s.menu.report(Ok(()), "Left/Right: choose. Enter: confirm. Esc: cancel.");
        }
        _ => {
            let Some(item) = s.menu.selected() else { return false };
            return change::edit(s, item, action, now);
        }
    }
    true
}

fn option<'a>(s: &'a State, key: &str) -> Option<&'a Opt> {
    s.opts.iter().find(|o| o.def.key == key)
}

#[cfg(test)]
pub(crate) fn first_binding_row() -> usize {
    catalog::items(Tab::Controls).iter().position(|&item| item == Item::Control(Id::Bind(0))).unwrap()
}
