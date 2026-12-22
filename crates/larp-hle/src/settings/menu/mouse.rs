//! Translate window samples using the very view that was drawn.

use super::*;
use larp_overlay::Point;
use pointer::Pointer;

/// Rows a step of the wheel moves the list.
const WHEEL: i32 = 3;

pub(super) fn poll(s: &mut State, pointer: Option<Pointer>, now: Instant) -> bool {
    let Some(p) = pointer else { return false };
    let Some(at) = overlay::settings_point(p.at) else { return false };
    // A click is for what the picture on screen shows there.
    (p.wheel != 0 || overlay::settings_point_is_current(at)) && handle(s, p, at, now)
}

pub(super) fn handle(s: &mut State, p: Pointer, at: Point, now: Instant) -> bool {
    let Some(view) = &s.menu.shown else { return false };
    if p.wheel != 0 {
        let top = (view.top as i32 + p.wheel * WHEEL).clamp(0, view.top_most() as i32);
        return act(s, Action::Scroll(top as usize), now);
    }
    // A nudge of the mouse does not leave a row that is open; a click does.
    if !p.pressed && (!p.moved || p.down || s.menu.editing) {
        return false;
    }
    let Some(target) = view.target(at) else { return false };
    let mut dirty = false;
    if let Target::Row(i) | Target::Previous(i) | Target::Next(i) | Target::Press(i) = target {
        let item = s.menu.items[i];
        dirty |= act(s, Action::Select(item), now);
        if s.menu.selected() != Some(item) {
            return dirty; // The last change was not saved. Its message stays up.
        }
    }
    if !p.pressed {
        return dirty;
    }
    dirty | match target {
        Target::Tab(page) => act(s, Action::Tab(page), now),
        Target::Previous(_) => act(s, Action::Step(-1), now),
        Target::Next(_) => act(s, Action::Step(1), now),
        Target::Press(_) => act(s, Action::Press, now),
        Target::Row(_) => false,
    }
}
