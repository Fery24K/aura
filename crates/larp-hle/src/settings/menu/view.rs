//! Build a picture and its row-to-item map together, only on changes.

use super::*;
use change::default_value;
use larp_game::settings::When;
use larp_overlay::settings::{Control, Setting, Tag};

pub(super) fn refresh(s: &mut State, now: Instant, mut dirty: bool) {
    if s.menu.sampled.is_none_or(|t| now.duration_since(t) >= Duration::from_millis(500)) {
        let frame_gen = larp_gpu::dlssfg::live();
        dirty |= frame_gen != s.menu.frame_gen;
        s.menu.frame_gen = frame_gen;
        s.menu.sampled = Some(now);
    }
    if !dirty {
        return;
    }
    let view = build(s);
    if s.menu.shown.as_ref() != Some(&view) {
        overlay::show_settings(view.clone());
        s.menu.shown = Some(view);
    }
}

pub(super) fn build(s: &mut State) -> SettingsView {
    let page = s.menu.page;
    let tab = Tab::ALL[page];
    let mut items = catalog::items(tab);
    items.retain(|&item| !matches!(item, Item::Option(key) if option(s, key).is_none()));
    let selected = s.menu.selected().and_then(|item| items.iter().position(|&i| i == item)).unwrap_or_default();
    let item = items.get(selected).copied();
    s.menu.positions[page].item = item;
    let mut view = SettingsView {
        tabs: Tab::ALL.map(|t| t.name().into()).into(),
        tab: page,
        note: tab.note().into(),
        rows: items.iter().map(|&item| setting(s, item)).collect(),
        selected,
        top: s.menu.positions[page].top,
        about: item.map(|i| about(s, i)).unwrap_or_default(),
        effect: item.map(|i| effect(s, i)).unwrap_or_default(),
        status: s.menu.status.clone().or_else(|| item.and_then(|i| status(s, i))).unwrap_or_default(),
        hints: if s.menu.rebind.is_some() {
            "Press a key or Mouse1 to Mouse5  Esc cancel  Del clear  F10 hide".into()
        } else if s.menu.editing {
            "Left/Right choose  Enter confirm  Esc cancel  F10 cancel and close".into()
        } else {
            "Up/Down move  Left/Right page  Enter change  Del default  Esc close".into()
        },
    };
    s.menu.items = items;
    view.top = view.top.min(view.top_most());
    if std::mem::take(&mut s.menu.reveal) {
        view.top = view.top_for(selected);
    }
    s.menu.positions[page].top = view.top;
    view
}

fn value(s: &State, opt: &Opt) -> String {
    let pick = s.menu.shown_index(Item::Option(opt.def.key)).or(opt.wanted);
    match (pick, default_value(s, opt)) {
        (Some(_), _) => opt.text(pick),
        (None, _) if framegen::is_auto(s, opt) => framegen::auto_label(&s.menu.frame_gen),
        (None, Some(v)) => format!("default ({})", opt.number(v)),
        (None, None) => opt.text(None),
    }
}

fn setting(s: &State, item: Item) -> Setting {
    let pending = s.menu.shown_index(item);
    match item {
        Item::Option(key) => {
            let opt = option(s, key).unwrap();
            let when = match (framegen::report(s, key).tag, opt.when(s.live)) {
                (Some(tag), _) => Tag::new(tag, true),
                (None, When::Now) => Tag::new("now", false),
                (None, When::Reset) => Tag::new("now, resets", false),
                (None, When::Start(_)) => Tag::new("next start", true),
            };
            Setting { label: opt.def.label.into(), value: value(s, opt), control: Control::Step, when }
        }
        Item::Control(id) => {
            let label = controls::words(id).0.into();
            if let Some((_, value)) = controls::fixed(id) {
                return Setting { label, value: value.into(), control: Control::Fixed, when: Tag::new("environment", true) };
            }
            let listening = s.menu.rebind.as_ref().is_some_and(|rb| id == Id::Bind(rb.control_idx));
            let (mut value, control) = controls::control(id, pending, listening);
            if id == Id::ResetDefaults && s.menu.armed {
                value = "Press again to reset".into();
            }
            let later = controls::next_start(id);
            Setting { label, value, control, when: Tag::new(if later { "next start" } else { "now" }, later) }
        }
    }
}

fn about(s: &State, item: Item) -> String {
    match item {
        Item::Option(key) => option(s, key).unwrap().def.about.into(),
        Item::Control(id) => {
            let about = controls::words(id).1;
            match controls::fixed(id) {
                Some((var, _)) => format!("{about} The environment variable {var} fixes this value."),
                None => about.into(),
            }
        }
    }
}

/// When a change takes effect, or what keeps the setting from working.
fn effect(s: &State, item: Item) -> Tag {
    match item {
        Item::Option(key) => {
            let report = framegen::report(s, key);
            if let Some(notice) = report.notice {
                return Tag::new(notice, true);
            }
            let opt = option(s, key).unwrap();
            let when = opt.when(s.live);
            let mut text = crate::settings::file::when(when);
            if s.menu.shown_index(item).or(opt.wanted).is_some() && let Some(v) = default_value(s, opt) {
                text.push_str(&format!(" Default: {}.", opt.number(v)));
            }
            Tag::new(text, matches!(when, When::Start(_)))
        }
        Item::Control(id) if controls::fixed(id).is_some()
            || matches!(id, Id::ResetDefaults | Id::ExportSettings | Id::ImportSettings) => Tag::default(),
        Item::Control(id) => {
            let later = controls::next_start(id);
            let mut text = crate::settings::file::when(if later { When::Start("read there") } else { When::Now });
            if !controls::is_default(id) {
                text.push_str(&format!(" Default: {}.", controls::default_text(id)));
            }
            Tag::new(text, later)
        }
    }
}

fn status(s: &State, item: Item) -> Option<Status> {
    let text = match item {
        Item::Control(Id::ExportSettings | Id::ImportSettings) => return None,
        Item::Control(id) if controls::waits_for_start(id, s.menu.shown_index(item)) => "Saved for the next start.".into(),
        Item::Control(_) => controls::active().err()?.to_owned(),
        Item::Option(key) => {
            let opt = option(s, key)?;
            if s.manager.is_none() && opt.def.target.in_block() {
                return Some(Status { text: "This game build cannot apply this setting.".into(), problem: true });
            }
            if let Some(line) = framegen::status(s, key) {
                return Some(line);
            }
            if matches!(opt.when(s.live), When::Start(_)) && opt.running != opt.wanted {
                format!("This run: {}", opt.text(opt.running))
            } else {
                crate::settings::ours_status(opt.def)
            }
        }
    };
    (!text.is_empty()).then_some(Status { text, problem: false })
}
