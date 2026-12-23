use super::*;
use crate::modules::gameinput::mnk;
use crate::settings::{QUEUED, file, state};
use change::change;
use input::{poll, poll_with_pad_ids};
use larp_game::settings::{Target as OptionTarget, When};
use larp_overlay::{Point, settings::Control};
use pointer::Pointer;

// Run tests that touch the camera, GPU settings or live controls in a fresh
// process. Never let a test initialize the player's bindings store.
fn isolated(extra: &[(&str, &str)]) -> bool {
    const CHILD: &str = "LARP_TEST_MENU_CHILD";
    let current = std::thread::current();
    let name = current.name().unwrap();
    if std::env::var(CHILD).as_deref() == Ok(name) {
        return true;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env(CHILD, name)
        .env("LARP_MNK", "0")
        .envs(extra.iter().copied())
        .output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed;"),
        "{stdout}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    false
}

fn open_menu() -> State {
    State {
        path: Default::default(),
        file: file::File::parse(""),
        opts: Vec::new(),
        menu: Menu { open: true, ..Menu::default() },
        manager: None,
        live: false,
        applied: false,
    }
}

fn select(s: &mut State, tab: Tab, item: Item) {
    s.menu.page = Tab::ALL.iter().position(|&t| t == tab).unwrap();
    s.menu.positions[s.menu.page].item = Some(item);
    s.menu.reveal = true;
    s.menu.shown = Some(view::build(s));
    assert_eq!(s.menu.selected(), Some(item));
}

fn menu_with_options() -> State {
    let mut s = open_menu();
    s.opts = crate::settings::options(&s.path, &s.file);
    for opt in &mut s.opts {
        opt.env = None;
    }
    s
}

#[test]
fn close_returns_gameplay_at_the_deadline_and_tracks_only_the_original_press() {
    for (action, keys) in [(TOGGLE, &[0x79][..]), (BACK, &[0x1b][..]), (PAD_BACK, &[][..])] {
        let mut s = open_menu();
        assert!(poll(&mut s, action, true, keys));
        assert!(!s.menu.open);
        assert!(poll(&mut s, action, true, keys));
        s.menu.swallow.as_mut().unwrap().deadline = Instant::now();
        let mut moving = keys.to_vec();
        moving.push(b'W');
        assert!(!poll(&mut s, action | UP, true, &moving));
        assert_eq!(s.menu.swallow.as_ref().unwrap().sources, action);
        assert!(!poll(&mut s, UP, true, b"W"));
        assert!(s.menu.swallow.is_none());
        assert!(!poll(&mut s, 0, false, &[]));
        assert!(!poll(&mut s, BACK, true, &[0x1b]));
    }
}

#[test]
fn closing_back_follows_only_continuous_visible_connections() {
    use crate::modules::gameinput::back_sample;
    let sample = |reports: &[(u64, bool)]| back_sample(true, Some((1, true)), true, reports);
    let hid = sample(&[(8, true)]);
    let replaced = sample(&[(7, true), (8, false)]);
    let disconnected = sample(&[(7, true)]);
    let overlap = back_sample(false, Some((1, true)), false, &[(8, true)]);
    let host = back_sample(false, Some((1, true)), false, &[]);
    let script = back_sample(false, None, true, &[]);
    let script_on_idle_pad = back_sample(false, Some((1, false)), true, &[]);
    assert_eq!(script_on_idle_pad.held, SCRIPT_BACK);
    let both = back_sample(false, Some((1, true)), true, &[]);
    assert_eq!(hid.held, PAD_BACK << 4);
    assert_eq!(sample(&[(7, false), (8, true)]).held, 0);
    assert_eq!(both.held, PAD_BACK | SCRIPT_BACK);
    assert_eq!(overlap.held, PAD_BACK | (PAD_BACK << 4));
    let read = |s: &mut State, b: BackPads| poll_with_pad_ids(s, b.held, b.held != 0, &[], b.ids);
    for (first, next, last, taken) in [
        (hid, hid, hid, true),
        (hid, replaced, replaced, false),
        (hid, replaced, hid, false),
        (hid, disconnected, disconnected, false),
        (overlap, host, host, true),
        (overlap, hid, hid, true),
        (host, both, script, false),
        (script, both, host, false),
        (script_on_idle_pad, both, host, false),
        (both, script, script, true),
        (host, host, back_sample(false, Some((2, true)), false, &[]), false),
        (both, hid, hid, false),
    ] {
        let mut s = open_menu();
        assert!(read(&mut s, first));
        assert!(!s.menu.open);
        s.menu.swallow.as_mut().unwrap().deadline = Instant::now() + Duration::from_secs(3600);
        assert!(read(&mut s, next));
        s.menu.swallow.as_mut().unwrap().deadline = Instant::now();
        assert!(!read(&mut s, last));
        assert_eq!(s.menu.swallow.is_some(), taken, "{first:?} -> {next:?} -> {last:?}");
    }
}

fn poll_back(s: &mut State, sources: u32) -> bool {
    let keys: &[u8] = if sources & BACK != 0 { &[0x1b] } else { &[] };
    poll(s, sources, sources != 0, keys)
}

#[test]
fn back_handoff_without_a_neutral_poll_keeps_only_the_grace_period() {
    for (first, second) in [(BACK, PAD_BACK), (PAD_BACK, BACK), (PAD_BACK, PAD_BACK << 1)] {
        let mut s = open_menu();
        assert!(poll_back(&mut s, first));
        assert!(!s.menu.open);
        assert!(poll_back(&mut s, second));
        s.menu.swallow.as_mut().unwrap().deadline = Instant::now();
        assert!(!poll_back(&mut s, second));
        assert!(s.menu.swallow.is_none());
    }
}

#[test]
fn back_handoff_during_overlap_waits_only_for_continuous_closing_presses() {
    for (first, second) in [(BACK, PAD_BACK), (PAD_BACK, BACK), (PAD_BACK << 4, PAD_BACK << 1)] {
        let mut s = open_menu();
        assert!(poll_back(&mut s, first));
        s.menu.swallow.as_mut().unwrap().deadline = Instant::now();
        assert!(!poll_back(&mut s, first | second));
        assert_eq!(s.menu.swallow.as_ref().unwrap().sources, first);
        assert!(!poll_back(&mut s, second));
        assert!(s.menu.swallow.is_none());

        // Both closed together. Once released, the first button cannot
        // take over again when the second is finally released.
        let mut s = open_menu();
        assert!(poll_back(&mut s, first | second));
        s.menu.swallow.as_mut().unwrap().deadline = Instant::now();
        assert!(!poll_back(&mut s, second));
        assert!(!poll_back(&mut s, first | second));
        assert_eq!(s.menu.swallow.as_ref().unwrap().sources, second);
        assert!(!poll_back(&mut s, first));
        assert!(s.menu.swallow.is_none());
    }
}

#[test]
fn a_neutral_poll_releases_immediately_but_drift_and_unrelated_holds_are_bounded() {
    let mut s = open_menu();
    assert!(poll(&mut s, TOGGLE, true, &[0x79]));
    assert!(!poll(&mut s, 0, false, &[]));
    assert!(!poll(&mut s, 0, true, b"W"));

    // A trigger or mild drift contributes only to "anything". Larger
    // left-stick drift also contributes a menu direction.
    for (held, keys) in [(0, &[][..]), (UP, &[][..]), (0, &b"W"[..]), (BACK, &[0x1b][..])] {
        let mut s = open_menu();
        assert!(poll(&mut s, TOGGLE | held, true, &[0x79]));
        assert!(poll(&mut s, held, true, keys));
        s.menu.swallow.as_mut().unwrap().deadline = Instant::now();
        assert!(!poll(&mut s, held, true, keys));
        assert!(s.menu.swallow.is_none());
        assert!(!poll(&mut s, held, true, keys));
    }
}

#[test]
fn reopening_cancels_the_previous_hold_and_a_new_back_press_is_not_the_old_one() {
    let mut s = open_menu();
    assert!(poll(&mut s, TOGGLE, true, &[0x79]));
    assert!(poll(&mut s, 0, true, &[]));
    assert!(poll(&mut s, TOGGLE, true, &[0x79]));
    assert!(s.menu.open && s.menu.swallow.is_none());
    assert!(poll(&mut s, 0, false, &[]));

    assert!(poll(&mut s, PAD_BACK, true, &[]));
    assert!(poll(&mut s, 0, true, &[]));
    s.menu.swallow.as_mut().unwrap().deadline = Instant::now();
    assert!(!poll(&mut s, PAD_BACK, true, &[]));
}

#[test]
fn escape_cancels_even_when_confirm_releases_in_the_same_poll() {
    for confirm in [0, CONFIRM] {
        let mut s = open_menu();
        s.menu.rebind = Some(Rebind { wait_release: true, ..Default::default() });
        assert!(poll(&mut s, CONFIRM, true, &[0x0d]));
        assert!(poll(&mut s, confirm | BACK, true, &[0x1b]));
        assert!(s.menu.open && s.menu.rebind.is_none());
        assert_eq!(s.menu.status.as_ref().map(|s| s.text.as_str()), Some("Rebind cancelled."));
        assert!(poll(&mut s, BACK, true, &[0x1b, b'K']));
        assert!(s.menu.open && s.menu.rebind.is_none());
    }
}

#[test]
fn escape_beats_a_fresh_key_and_click_on_release_or_during_rebind() {
    use windows_sys::Win32::UI::WindowsAndMessaging::WM_LBUTTONDOWN;

    // The bindings store and mouse queue are process-wide. An empty file
    // loads built-in defaults. Block the atomic writer even on regression.
    const CHILD: &str = "LARP_TEST_REBIND_ESCAPE";
    let Some(root) = std::env::var_os(CHILD) else {
        let root = std::env::temp_dir().join(format!("larp-rebind-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("bindings.ini");
        std::fs::File::create_new(&path).unwrap();
        let blocker = path.with_extension("ini.new");
        std::fs::create_dir(&blocker).unwrap();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", std::thread::current().name().unwrap(), "--nocapture"])
            .env(CHILD, &root)
            .env("LARP_MNK", "1")
            .env("LARP_MNK_BINDINGS", &path)
            .env("LARP_DATA_DIR", &path)
            .output();
        std::fs::remove_dir(blocker).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(root).unwrap();
        let output = output.unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("1 passed;"),
            "{stdout}{}",
            String::from_utf8_lossy(&output.stderr)
        );
        return;
    };
    let root = std::path::PathBuf::from(root);
    let path = root.join("bindings.ini");
    assert_eq!(root.parent(), Some(std::env::temp_dir().as_path()));
    assert_eq!(std::env::var_os("LARP_MNK_BINDINGS").as_deref(), Some(path.as_os_str()));
    assert!(path.is_file() && path.with_extension("ini.new").is_dir());
    assert_eq!(mnk::bindings_path(), Some(path));

    for (capturing, click) in [(false, false), (true, false), (true, true)] {
        let mut s = open_menu();
        select(&mut s, Tab::Controls, Item::Control(Id::Bind(0)));
        assert!(poll(&mut s, CONFIRM, true, &[0x0d, b'W']));
        assert!(s.menu.rebind.as_ref().unwrap().wait_release);
        if capturing {
            assert!(poll(&mut s, 0, true, b"W"));
            assert!(!s.menu.rebind.as_ref().unwrap().wait_release);
        }
        if click {
            assert_eq!(mnk::window_message(std::ptr::null_mut(), WM_LBUTTONDOWN, 0, 0), Some(0));
        }
        // K precedes Escape so ordinary first-key selection would try to save.
        assert!(poll(&mut s, BACK, true, &[b'W', b'K', 0x1b]));
        assert!(s.menu.open && s.menu.rebind.is_none());
        // A save attempt, including a failed one, reports a different note.
        assert_eq!(s.menu.status.as_ref().map(|s| s.text.as_str()), Some("Rebind cancelled."));
        assert_eq!(mnk::take_rebind_mouse_vk(), None);
        assert!(poll(&mut s, BACK, true, &[b'W', b'K', 0x1b]));
        assert!(s.menu.open);

        // Start another edit without releasing W or K. Neither key nor
        // the cancelled click may complete it, even after both keys lift.
        assert!(poll(&mut s, CONFIRM, true, &[0x0d, b'W', b'K']));
        assert!(poll(&mut s, 0, true, b"WK"));
        assert!(poll(&mut s, 0, true, b"WK"));
        assert!(poll(&mut s, 0, false, &[]));
        let rb = s.menu.rebind.as_mut().unwrap();
        assert!(!rb.wait_release);
        assert_eq!(rb.next_key(b"K"), Some(b'K'));
        assert!(poll(&mut s, BACK, true, &[0x1b]));
        assert_eq!(s.menu.status.as_ref().map(|s| s.text.as_str()), Some("Rebind cancelled."));
    }
}

#[test]
fn rebind_skips_fullscreen_in_either_release_order_but_accepts_standalone_keys() {
    for alt in [0x12, 0xA4, 0xA5] {
        for last in [alt, 0x0D] {
            let mut rb = Rebind::default();
            assert_eq!(rb.next_key(&[alt]), None);
            assert_eq!(rb.next_key(&[alt, 0x0D]), None);
            assert_eq!(rb.next_key(&[last]), None);
            assert_eq!(rb.next_key(&[]), None);
            assert_eq!(rb.next_key(&[0x0D]), Some(0x0D));
        }
        let mut rb = Rebind::default();
        assert_eq!(rb.next_key(&[alt]), None);
        assert_eq!(rb.next_key(&[]), Some(alt));
    }
}

#[test]
fn rebind_ignores_preexisting_keys_and_f10_can_always_close() {
    let mut s = open_menu();
    s.menu.rebind = Some(Rebind { wait_release: true, ..Default::default() });
    assert!(poll(&mut s, CONFIRM, true, &[0x0d, b'W']));
    assert!(poll(&mut s, 0, true, b"W"));
    let rb = s.menu.rebind.as_mut().unwrap();
    assert!(!rb.wait_release);
    assert_eq!(rb.next_key(b"W"), None);
    assert_eq!(rb.next_key(&[b'W', 0x10, b'K']), Some(b'K'));
    assert_eq!(rb.next_key(&[]), None);
    assert_eq!(rb.next_key(b"W"), Some(b'W'));
    // Escape cancels the rebind. A held Escape must not close the menu too.
    assert!(poll(&mut s, BACK, true, &[0x1b]));
    assert!(s.menu.open && s.menu.rebind.is_none());
    assert!(poll(&mut s, BACK, true, &[0x1b]));
    assert!(s.menu.open);
    assert!(poll(&mut s, BACK | TOGGLE, true, &[0x1b, 0x79]));
    assert!(!s.menu.open);
    for wait_release in [false, true] {
        let mut s = open_menu();
        s.menu.rebind = Some(Rebind { wait_release, ..Default::default() });
        assert!(poll(&mut s, CONFIRM | TOGGLE, true, &[0x0d, 0x79]));
        assert!(!s.menu.open && s.menu.rebind.is_none());
        s.menu.swallow.as_mut().unwrap().deadline = Instant::now();
        assert!(!poll(&mut s, TOGGLE, true, &[0x79]));
        assert_eq!(s.menu.swallow.as_ref().unwrap().sources, TOGGLE);
        assert!(!poll(&mut s, CONFIRM, true, &[0x0d]));
    }
}

#[test]
fn reflection_quality_waits_for_restart_in_both_directions() {
    use crate::settings::{BLOCK_SIZE, applying, load};
    use std::sync::atomic::Ordering;

    if !isolated(&[]) { return }
    let root = std::env::temp_dir().join(format!("larp-reflections-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let path = root.join("settings.ini");
    std::fs::write(&path, "[untested]\nreflection_quality = default\n").unwrap();
    let apply = |title: i32| {
        let mut block = [0u8; BLOCK_SIZE];
        block[0x4c4..0x4c8].copy_from_slice(&title.to_le_bytes());
        // SAFETY: this test owns a complete, writable settings block.
        unsafe { applying(block.as_mut_ptr()) };
        i32::from_le_bytes(block[0x4c4..0x4c8].try_into().unwrap())
    };
    load(path.clone());
    assert_eq!(apply(0), 0);
    for (choice, saved, title, current, next) in [
        (Some(3), "ultra", 0, 0, 3),
        (Some(0), "low", 1, 3, 0),
        (None, "default", 1, 0, 1),
    ] {
        {
            let mut guard = state();
            let s = guard.as_mut().unwrap();
            s.live = true;
            let i = s.opts.iter().position(|o| o.def.key == "reflection_quality").unwrap();
            change(s, i, choice);
            let opt = &s.opts[i];
            assert!(matches!(opt.when(s.live), When::Start(_)));
            assert_ne!(opt.wanted, opt.running);
            assert_eq!(opt.queued, None);
            assert!(!QUEUED.load(Ordering::Acquire));
        }
        assert_eq!(apply(title), current);
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            format!("[untested]\nreflection_quality = {saved}\n")
        );
        load(path.clone());
        assert_eq!(apply(1), next);
    }

    let mut guard = state();
    let s = guard.as_mut().unwrap();
    s.live = true;
    for (key, when) in [("mirror_quality", When::Reset), ("particle_quality", When::Now)] {
        let i = s.opts.iter().position(|o| o.def.key == key).unwrap();
        assert_eq!(s.opts[i].when(s.live), when);
        change(s, i, Some(1));
        assert_eq!(s.opts[i].queued, Some(Some(1)));
        assert!(QUEUED.swap(false, Ordering::AcqRel));
    }
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(root).unwrap();
}

#[test]
fn upscaler_mode_default_resets_without_baking_in_the_profile() {
    use crate::console::{self, Console};
    if !isolated(&[]) { return }
    let mut s = open_menu();
    s.path = std::env::temp_dir().join(format!("larp-upscaler-menu-{}.ini", std::process::id()));
    let contents = "[picture]\nupscaler = off\nupscaler_mode = performance\n";
    std::fs::write(&s.path, contents).unwrap();
    s.file = file::File::parse(contents);
    s.opts = crate::settings::options(&s.path, &s.file);
    let i = s.opts.iter().position(|o| o.def.target == OptionTarget::UpscalerScale).unwrap();
    s.opts[i].env = None;

    for (profile, label) in [
        (Console::SeriesX, "default (performance)"),
        (Console::SeriesS, "default (quality)"),
        (Console::SeriesX, "default (performance)"),
    ] {
        console::set(profile);
        assert_eq!(s.opts[i].text(None), label);

        assert_eq!(s.opts[i].text(s.opts[i].wanted), "performance");
    }
    console::set(Console::SeriesS);
    assert!(!larp_gpu::dlss::native_available());
    let performance = s.opts[i].wanted;
    let native = s.opts[i].def.choices.iter().position(|c| c.text == "native").unwrap();
    s.opts[i].wanted = Some(native);
    let steps = change::Steps::option(&s, &s.opts[i]);
    assert!(!steps.order.contains(&native));
    assert_eq!(s.opts[i].def.choices[steps.order[steps.at.unwrap()]].text, "quality");
    assert_eq!(s.opts[i].wanted, Some(native));
    s.opts[i].wanted = performance;
    let mut request = 0_u8;
    larp_gpu::dlss::reset_hooked(&raw mut request as usize);
    larp_gpu::dlss::render_thread_hooked();
    assert_eq!(s.opts[i].when(s.live), When::Reset);
    for choice in [None, performance, None] {
        change(&mut s, i, choice);
        assert_eq!(s.opts[i].running, choice);
        assert_eq!(s.opts[i].text(choice), if choice.is_some() { "performance" } else { "default (quality)" });
        let saved = std::fs::read_to_string(&s.path).unwrap();
        assert!(saved.contains("upscaler = off"));
        assert_eq!(crate::settings::options(&s.path, &file::File::parse(&saved))[i].running, choice);
    }
    std::fs::remove_file(s.path).unwrap();
}

#[test]
fn rain_fix_changes_live_and_reset_restores_the_launcher_default() {
    if !isolated(&[]) { return }
    let mut s = open_menu();
    s.path = std::env::temp_dir().join(format!("larp-rain-menu-{}.ini", std::process::id()));
    let contents = "[picture]\nrain_fix = default\n; keep\n";
    std::fs::write(&s.path, contents).unwrap();
    s.file = file::File::parse(contents);
    s.opts = crate::settings::options(&s.path, &s.file);
    let i = s.opts.iter().position(|o| o.def.target == OptionTarget::RainFix).unwrap();

    assert_eq!(s.opts[i].when(false), When::Now);
    assert_eq!(s.opts[i].written(), None);
    for (pick, expected) in [(Some(1), Some(true)), (Some(0), Some(false)), (None, None)] {
        change(&mut s, i, pick);
        assert_eq!(crate::settings::rain_fix(), expected);
        let saved = std::fs::read_to_string(&s.path).unwrap();
        assert!(saved.contains("; keep"));
        let reread = crate::settings::options(&s.path, &file::File::parse(&saved));
        assert_eq!(reread[i].running, pick);
    }
    std::fs::remove_file(s.path).unwrap();
}

#[test]
fn neural_rendering_round_trips_launcher_and_f10_choices() {
    if !isolated(&[]) { return }
    use crate::settings::options;
    use larp_gpu::dlss::nr;

    let mut s = open_menu();
    s.path = std::env::temp_dir().join(format!("larp-nr-menu-{}.ini", std::process::id()));
    let launcher = "[picture]\nneural_rendering = off\nneural_rendering_scale = 75%\n; keep\n";
    std::fs::write(&s.path, launcher).unwrap();
    s.file = file::File::parse(launcher);
    s.opts = options(&s.path, &s.file);
    let find = |target| s.opts.iter().position(|o| o.def.target == target).unwrap();
    let on = find(OptionTarget::NeuralRendering);
    let scale = find(OptionTarget::NeuralRenderingScale);
    for index in [on, scale] {
        let opt = &s.opts[index];

        assert_eq!(opt.when(false), When::Now);
        crate::settings::ours(opt.def, opt.written());
    }
    assert!(!nr::asked());
    assert_eq!(nr::scale(), 0.75);
    change(&mut s, on, Some(1));
    change(&mut s, scale, Some(2));
    assert!(nr::asked());
    assert_eq!(nr::scale(), 0.5);
    let saved = std::fs::read_to_string(&s.path).unwrap();
    assert!(saved.contains("; keep"));
    let reread = options(&s.path, &file::File::parse(&saved));
    assert_eq!(reread[on].written(), Some(1.0));
    assert_eq!(reread[scale].written(), Some(0.5));
    change(&mut s, on, None);
    change(&mut s, scale, None);
    assert!(!nr::asked());
    assert_eq!(nr::scale(), 1.0);
    std::fs::remove_file(s.path).unwrap();
}

/// Enter opens the row, the key picks, Enter keeps.
fn choose(s: &mut State, key: u32) {
    press(s, CONFIRM);
    press(s, key);
    press(s, CONFIRM);
}

fn press(s: &mut State, key: u32) {
    let now = s.menu.sampled.unwrap_or_else(Instant::now);
    assert!(input::poll_at(s, key, true, &[], now));
    assert!(input::poll_at(s, 0, false, &[], now));
}

#[test]
fn pad_settings_and_f7_still_work_without_mouse_and_keyboard() {
    if !isolated(&[("LARP_PROMPTS", "dualsense")]) { return }
    assert!(!mnk::enabled());
    let mut s = menu_with_options();
    s.path = std::env::temp_dir().join(format!("larp-pad-menu-{}.ini", std::process::id()));
    std::fs::write(&s.path, "[picture]\n; keep\n").unwrap();
    let key = "right_stick_curve";
    select(&mut s, Tab::Picture, Item::Option(key));
    choose(&mut s, RIGHT);
    let opt = option(&s, key).unwrap();
    assert!(opt.running.is_some() && opt.running == opt.wanted && opt.queued.is_none());
    press(&mut s, RESET);
    assert_eq!(option(&s, key).unwrap().running, None);
    select(&mut s, Tab::Controls, Item::Control(Id::InvertY));
    press(&mut s, CONFIRM);
    assert!(s.menu.status.as_ref().unwrap().problem && s.menu.pending.is_none());
    select(&mut s, Tab::Controls, Item::Control(Id::PromptStyle));
    let v = s.menu.shown.as_ref().unwrap();
    let row = &v.rows[v.selected];
    assert_eq!((row.value.as_str(), row.control, row.when.text.as_str()), ("PlayStation", Control::Fixed, "environment"));
    assert!(v.about.contains("LARP_PROMPTS"));
    for action in [Action::Step(-1), Action::Reset] {
        assert!(!act(&mut s, action, Instant::now()));
    }
    assert!(poll(&mut s, BACK, true, &[]));
    assert!(!poll(&mut s, 0, false, &[]));
    for on in [true, false] {
        assert!(!poll(&mut s, FIRST_PERSON, true, &[]));
        assert_eq!(crate::firstperson::on(), on);
        assert!(!poll(&mut s, 0, false, &[]));
    }
    assert!(std::fs::read_to_string(&s.path).unwrap().contains("; keep"));
    std::fs::remove_file(s.path).unwrap();
}

#[test]
fn pages_wrap_and_remember_the_selection_and_the_first_row() {
    if !isolated(&[]) { return }
    let mut s = menu_with_options();
    s.menu.shown = Some(view::build(&mut s));
    let mut positions = Vec::new();
    for tab in Tab::ALL {
        assert_eq!(Tab::ALL[s.menu.page], tab);
        press(&mut s, UP);
        let view = s.menu.shown.as_ref().unwrap();
        assert_eq!(view.selected, s.menu.items.len() - 1);
        positions.push((s.menu.selected(), view.top));
        press(&mut s, NEXT_PAGE);
    }
    assert_eq!(s.menu.page, 0);
    assert!(positions.iter().all(|p| p.1 > 0));
    for pos in positions.into_iter().rev() {
        press(&mut s, PREV_PAGE);
        assert_eq!((s.menu.selected(), s.menu.shown.as_ref().unwrap().top), pos);
    }
}

#[test]
fn repeat_pause_selection_tab_close_and_reset_commit_the_last_step() {
    let mut s = menu_with_options();
    let key = "reflection_quality";
    s.path = std::env::temp_dir().join(format!("larp-step-{}.ini", std::process::id()));
    s.opts.iter_mut().find(|o| o.def.key == key).unwrap().title = Some(0.0);
    select(&mut s, Tab::Untested, Item::Option(key));
    assert!(s.menu.shown.as_ref().unwrap().status.problem);
    let start = Instant::now();
    assert!(input::poll_at(&mut s, CONFIRM, true, &[], start));
    assert!(s.menu.editing);
    let held = |s: &mut State, ms| input::poll_at(s, RIGHT, true, &[], start + Duration::from_millis(ms));
    assert!(held(&mut s, 0));
    assert!(held(&mut s, 349));
    assert_eq!(s.menu.pending.as_ref().unwrap().index, 1);
    assert!(held(&mut s, 350));
    assert_eq!(s.menu.pending.as_ref().unwrap().index, 2);
    // Nothing is saved on a pause: only Enter keeps the choice.
    assert!(input::poll_at(&mut s, 0, false, &[], start + Duration::from_millis(5000)));
    assert!(!s.path.exists());
    assert!(input::poll_at(&mut s, CONFIRM, true, &[], start + Duration::from_millis(5001)));
    assert!(input::poll_at(&mut s, 0, false, &[], start + Duration::from_millis(5002)));
    assert!(!s.menu.editing);
    assert_eq!(option(&s, key).unwrap().wanted, Some(2));
    assert_eq!(option(&s, key).unwrap().running, None);
    choose(&mut s, LEFT);
    assert_eq!(option(&s, key).unwrap().wanted, Some(1));
    press(&mut s, RESET);
    assert_eq!(option(&s, key).unwrap().wanted, None);
    assert!(std::fs::read_to_string(&s.path).unwrap().contains("reflection_quality = default"));
    // Escape drops the choice and leaves the menu open.
    press(&mut s, CONFIRM);
    press(&mut s, RIGHT);
    press(&mut s, BACK);
    assert!(s.menu.open && !s.menu.editing && s.menu.pending.is_none());
    assert_eq!(option(&s, key).unwrap().wanted, None);
    // Left and Right change the tab when no row is open.
    let page = s.menu.page;
    press(&mut s, RIGHT);
    assert_ne!(s.menu.page, page);
    press(&mut s, LEFT);
    assert_eq!(s.menu.page, page);
    // Without Enter nothing is kept: not by F10, another window, F7, a tab or another row.
    let before = std::fs::read_to_string(&s.path).unwrap();
    let leave: [fn(&mut State); 5] = [
        |s| _ = act(s, Action::Close(TOGGLE), Instant::now()),
        |s| input::suspend_at(s, Instant::now()),
        |s| _ = change::flush(s),
        |s| _ = act(s, Action::Tab(0), Instant::now()),
        |s| _ = act(s, Action::Select(s.menu.items[0]), Instant::now()),
    ];
    for leave in leave {
        s.menu.open = true;
        select(&mut s, Tab::Untested, Item::Option(key));
        press(&mut s, 0);
        press(&mut s, CONFIRM);
        press(&mut s, RIGHT);
        assert!(s.menu.editing && s.menu.pending.is_some());
        leave(&mut s);
        assert!(!s.menu.editing && s.menu.pending.is_none());
        assert_eq!(option(&s, key).unwrap().wanted, None);
        assert_eq!(std::fs::read_to_string(&s.path).unwrap(), before);
    }
    std::fs::remove_file(&s.path).unwrap();
}

#[test]
fn losing_focus_disarms_the_keyboard_reset_and_refreshes_its_prompt() {
    if !isolated(&[]) { return }
    let mut s = menu_with_options();
    s.menu.armed = true;
    select(&mut s, Tab::Controls, Item::Control(Id::ResetDefaults));
    let prompt = |s: &State| {
        let view = s.menu.shown.as_ref().unwrap();
        view.rows[view.selected].value.clone()
    };
    assert_eq!(prompt(&s), "Press again to reset");
    input::suspend_at(&mut s, Instant::now());
    assert!(s.menu.open && !s.menu.armed);
    assert_eq!(prompt(&s), "Press Enter");
}

#[test]
fn losing_focus_ends_a_rebind_and_ignores_what_is_still_held_on_return() {
    if !isolated(&[]) { return }
    let mut s = menu_with_options();
    select(&mut s, Tab::Controls, Item::Control(Id::Bind(0)));
    s.menu.rebind = Some(Rebind::default());
    input::suspend_at(&mut s, Instant::now());
    assert!(s.menu.open && s.menu.rebind.is_none());
    let page = s.menu.page;
    assert!(poll(&mut s, NEXT_PAGE | TOGGLE | PAD_BACK, true, b"W"));
    assert!(s.menu.open && s.menu.page == page);
    assert!(poll(&mut s, 0, false, &[]));
    assert!(poll(&mut s, NEXT_PAGE, true, &[]));
    assert_ne!(s.menu.page, page);
}

#[test]
fn advanced_defaults_include_the_draw_distance() {
    let mut s = menu_with_options();
    for (key, title) in [("grass_lod", 1.0), ("lod_scale", 1.0), ("small_cull_threshold", 1.0)] {
        s.opts.iter_mut().find(|o| o.def.key == key).unwrap().title = Some(title);
    }
    let shown = |s: &State, key| change::effective(s, option(s, key).unwrap()).unwrap();
    assert_eq!(shown(&s, "grass_lod"), 1.0);
    let draw = s.opts.iter_mut().find(|o| o.def.target == OptionTarget::DrawScale).unwrap();
    draw.running = draw.def.choices.iter().position(|c| c.value == 0.5);
    assert!(draw.running.is_some());
    assert_eq!(["grass_lod", "lod_scale", "small_cull_threshold"].map(|key| shown(&s, key)), [0.5, 0.5, 2.0]);
}

#[test]
fn choosing_xess_frame_generation_waits_for_the_next_start() {
    let mut s = menu_with_options();
    let opt = s.opts.iter_mut().find(|o| o.def.target == OptionTarget::FrameGenerator).unwrap();
    let at = |text| opt.def.choices.iter().position(|c| c.text == text);
    let (fsr, xess) = (at("fsr"), at("xess"));
    opt.wanted = xess;
    assert!(matches!(opt.when(false), When::Start(_)));
    opt.wanted = fsr;
    assert_eq!(opt.when(false), When::Now);
}

#[test]
fn panel_edits_preview_before_save_round_trip_and_reset() {
    if !isolated(&[]) { return }
    use overlay::PanelPosition::*;
    let mut s = menu_with_options();
    s.path = std::env::temp_dir().join(format!("larp-overlays-{}.ini", std::process::id()));
    let text = "[picture]\n; keep\npanel_position = default\nmenu_scale = default\noverlay_opacity = default\n";
    std::fs::write(&s.path, text).unwrap();
    let state = || (overlay::panel_position(), overlay::menu_scale(), overlay::overlay_opacity());
    let defaults = (TopLeft, 100, 100);
    assert_eq!(state(), defaults);
    let now = Instant::now();
    for (key, step, saved, expected) in [
        ("panel_position", 1, "top-right", (TopRight, 100, 100)),
        ("panel_position", 3, "bottom-right", (BottomRight, 100, 100)),
        ("menu_scale", -4, "80%", (TopLeft, 80, 100)),
        ("menu_scale", 9, "115%", (TopLeft, 115, 100)),
        ("overlay_opacity", -99, "40%", (TopLeft, 100, 40)),
        ("overlay_opacity", -1, "95%", (TopLeft, 100, 95)),
    ] {
        assert!(file::default_text().contains(&format!("{key} = default\n")));
        select(&mut s, Tab::Picture, Item::Option(key));
        assert!(act(&mut s, Action::Step(step), now));
        assert_eq!(state(), expected);
        assert_eq!(std::fs::read_to_string(&s.path).unwrap(), text);
        assert!(change::flush(&mut s));
        let changed = std::fs::read_to_string(&s.path).unwrap();
        assert_eq!(changed, text.replace(&format!("{key} = default"), &format!("{key} = {saved}")));
        let opts = crate::settings::options(&s.path, &file::File::parse(&changed));
        let opt = opts.iter().find(|o| o.def.key == key).unwrap();
        assert_eq!(opt.def.choices[opt.running.unwrap()].text, saved);
        assert!(act(&mut s, Action::Reset, now));
        assert_eq!(state(), defaults);
        assert_eq!(std::fs::read_to_string(&s.path).unwrap(), text);
        assert!(!QUEUED.load(std::sync::atomic::Ordering::Acquire));
    }
    let path = s.path.clone();
    s.path = path.join("settings.ini");
    assert!(act(&mut s, Action::Step(-99), now));
    assert_eq!(overlay::overlay_opacity(), 40);
    assert!(!change::flush(&mut s));
    assert_eq!(state(), defaults);
    std::fs::remove_file(path).unwrap();
}

/// The reported RTX 3070 session: frame generation off at launch, DLSS not
/// loaded, then DLSS and 2x to 4x picked while the game runs.
#[test]
fn f10_never_shows_unloaded_dlss_frame_generation_as_active() {
    use larp_gpu::dlssfg::{Blocked, Cap, Live};
    if !isolated(&[]) { return }
    let mut s = menu_with_options();
    s.path = std::env::temp_dir().join(format!("larp-frame-gen-{}.ini", std::process::id()));
    std::fs::write(&s.path, "[picture]\nframe_generation = default\nframe_generator = default\n").unwrap();
    let two = Cap { most: 2, known: true };
    s.menu.frame_gen = Live {
        generators: [Err(Blocked::NeedsUnlock), Ok(two), Err(Blocked::Startup), Err(Blocked::NoUpscaler), Err(Blocked::NotInstalled)],
        auto: Some(larp_gpu::dlssfg::Backend::Fsr),
        upscaling: true,
        ..Live::default()
    };
    let now = Instant::now();
    let (rate, kind) = (Item::Option("frame_generation"), Item::Option("frame_generator"));
    // The row's value, when, whether that warns, what the panel says of it, and the status.
    let shown = |s: &State| {
        let v = s.menu.shown.as_ref().unwrap();
        let row = &v.rows[v.selected];
        (row.value.clone(), row.when.text.clone(), row.when.warn, v.effect.clone(), v.status.clone())
    };

    select(&mut s, Tab::Picture, rate);
    let (value, when, warn, effect, status) = shown(&s);
    assert_eq!((value.as_str(), when.as_str(), warn, effect.warn), ("default (off)", "now", false, false));
    assert!(status.text.contains("Ready: FSR") && !status.problem);

    // Auto works at once, through the generator that is there.
    assert!(act(&mut s, Action::Step(1), now));
    assert!(change::flush(&mut s));
    select(&mut s, Tab::Picture, kind);
    let (value, when, _, effect, _) = shown(&s);
    assert_eq!((value.as_str(), when.as_str(), effect.warn), ("Auto (FSR)", "now", false));

    // DLSS warns as soon as it shows, before and after it is saved.
    let pick = |s: &mut State, text: &str| {
        select(s, Tab::Picture, kind);
        assert!(act(s, Action::Reset, now));
        while s.menu.shown_index(kind).map(|i| option(s, "frame_generator").unwrap().def.choices[i].text) != Some(text) {
            let to = option(s, "frame_generator").unwrap().def.choices.iter().position(|c| c.text == text).unwrap();
            let at = change::Steps::option(s, option(s, "frame_generator").unwrap()).at.unwrap();
            if at == to {
                // Where Auto stands already: a step aside first.
                assert!(act(s, Action::Press, now));
                continue;
            }
            assert!(act(s, Action::Step(to as i32 - at as i32), now));
        }
    };
    pick(&mut s, "dlss");
    for saved in [false, true] {
        if saved {
            assert!(change::flush(&mut s));
            let said = s.menu.status.take().unwrap();
            assert!(said.text.contains("dlss") && said.text.contains("Restart required"), "{}", said.text);
        }
        for (item, name) in [(kind, "dlss"), (rate, "2x")] {
            if !saved && item == rate { continue }
            select(&mut s, Tab::Picture, item);
            let (value, when, warn, effect, status) = shown(&s);
            assert_eq!((value.as_str(), when.as_str(), warn), (name, "Restart required", true));
            assert!(effect.warn && effect.text.contains("Unlock frame generation") && effect.text.contains("pick FSR"), "{effect:?}");
            assert!(status.problem);
        }
    }

    // FSR brings it back at once. Above its rate, the row says what runs.
    pick(&mut s, "fsr");
    assert!(change::flush(&mut s));
    select(&mut s, Tab::Picture, rate);
    assert!(!shown(&s).2);
    assert!(act(&mut s, Action::Step(9), now));
    assert!(change::flush(&mut s));
    s.menu.frame_gen.running = Some((larp_gpu::dlssfg::Backend::Fsr, 2));
    select(&mut s, Tab::Picture, rate);
    let (value, when, _, effect, _) = shown(&s);
    assert_eq!((value.as_str(), when.as_str()), ("4x", "2x maximum"));
    assert_eq!(effect.text, "Active at 2x. FSR supports up to 2x.");
    let saved = std::fs::read_to_string(&s.path).unwrap();
    assert!(saved.contains("frame_generation = 4x") && saved.contains("frame_generator = fsr"), "{saved}");

    // Back on Auto, with the unlocker loaded at launch, 4x just works.
    select(&mut s, Tab::Picture, kind);
    assert!(act(&mut s, Action::Reset, now));
    s.menu.frame_gen.generators[0] = Ok(Cap { most: 4, known: true });
    s.menu.frame_gen.auto = Some(larp_gpu::dlssfg::Backend::Dlss);
    s.menu.status = None; // as a move to another row does
    for (item, name) in [(kind, "Auto (DLSS)"), (rate, "4x")] {
        select(&mut s, Tab::Picture, item);
        let (value, when, _, effect, status) = shown(&s);
        assert_eq!((value.as_str(), when.as_str(), effect.warn), (name, "now", false));
        assert!(item == kind || status.text.contains("Ready: DLSS, FSR"), "{status:?}");
    }

    // With upscaling off neither row applies now, and nothing is ready.
    s.menu.frame_gen.upscaling = false;
    s.menu.status = None;
    for item in [kind, rate] {
        select(&mut s, Tab::Picture, item);
        let (_, when, warn, effect, status) = shown(&s);
        assert_eq!((when.as_str(), warn), ("Not running", true));
        assert!(effect.text.contains("upscaling") && status.text.contains("Ready: None"), "{status:?}");
    }
    std::fs::remove_file(s.path).unwrap();
}

/// The launch's values are the defaults, and say so where nothing runs.
#[test]
fn a_generator_given_at_the_launch_still_warns_when_it_is_not_loaded() {
    use larp_gpu::dlssfg::{Blocked, Live};
    if !isolated(&[("LARP_FRAME_GENERATOR", "dlss"), ("LARP_FRAME_GENERATION", "2x")]) { return }
    let mut s = open_menu();
    s.opts = crate::settings::options(&s.path, &s.file);
    s.menu.frame_gen = Live { upscaling: true, ..Live::default() };
    s.menu.frame_gen.generators[0] = Err(Blocked::NotInstalled);
    for (key, value) in [("frame_generator", "default (dlss)"), ("frame_generation", "default (2x)")] {
        select(&mut s, Tab::Picture, Item::Option(key));
        let v = s.menu.shown.as_ref().unwrap();
        let row = &v.rows[v.selected];
        assert_eq!((row.value.as_str(), row.when.text.as_str()), (value, "Not installed"));
        assert!(v.effect.text.contains("not installed"));
    }
}

/// AURA: what the launch script gives is the default, never a lock: F10 changes it, the choice goes to
/// the file and wins at the next start, and Del brings the launch's value back.
#[test]
fn what_the_launch_gives_can_be_changed_in_f10() {
    if !isolated(&[("LARP_FRAME_RATE", "60"), ("LARP_MENU_SCALE", "0.85"), ("LARP_HDR", "on")]) { return }
    let mut s = open_menu();
    s.path = std::env::temp_dir().join(format!("larp-launch-menu-{}.ini", std::process::id()));
    let text = "[picture]\nframe_rate = default\nmenu_scale = default\nhdr = default\n";
    std::fs::write(&s.path, text).unwrap();
    s.file = file::File::parse(text);
    s.opts = crate::settings::options(&s.path, &s.file);
    crate::settings::ours(option(&s, "menu_scale").unwrap().def, option(&s, "menu_scale").unwrap().written());
    assert_eq!(overlay::menu_scale(), 85);
    for (key, launch, first, saved) in [
        ("frame_rate", 60.0, "default (60)", None),
        ("menu_scale", 0.85, "default (85%)", Some("90%")),
        ("hdr", 1.0, "default (on)", Some("off")),
    ] {
        select(&mut s, Tab::Picture, Item::Option(key));
        let row = |s: &State| s.menu.shown.as_ref().map(|v| v.rows[v.selected].clone()).unwrap();
        assert_eq!((row(&s).value.as_str(), row(&s).control), (first, Control::Step));
        assert_eq!(option(&s, key).unwrap().written(), Some(launch));
        assert!(act(&mut s, if saved == Some("off") { Action::Press } else { Action::Step(1) }, Instant::now()));
        assert!(change::flush(&mut s));
        let pick = option(&s, key).unwrap().wanted.unwrap();
        let chosen = option(&s, key).unwrap().def.choices[pick];
        assert!(saved.is_none_or(|text| text == chosen.text));
        assert_ne!(chosen.value, launch);
        // The next start, with the same launch variables.
        let file = std::fs::read_to_string(&s.path).unwrap();
        assert!(file.contains(&format!("{key} = {}", chosen.text)), "{file}");
        let again = crate::settings::options(&s.path, &file::File::parse(&file));
        assert_eq!(again.iter().find(|o| o.def.key == key).unwrap().written(), Some(chosen.value));
        select(&mut s, Tab::Picture, Item::Option(key));
        assert!(act(&mut s, Action::Reset, Instant::now()));
        select(&mut s, Tab::Picture, Item::Option(key));
        assert_eq!(row(&s).value, first);
    }
    assert_eq!((overlay::menu_scale(), std::fs::read_to_string(&s.path).unwrap().as_str()), (85, text));
    std::fs::remove_file(s.path).unwrap();
}

#[test]
fn the_mouse_selects_changes_and_scrolls_what_is_drawn() {
    if !isolated(&[]) { return }
    let mut s = menu_with_options();
    s.path = std::env::temp_dir().join(format!("larp-menu-click-{}.ini", std::process::id()));
    std::fs::write(&s.path, "").unwrap();
    select(&mut s, Tab::Picture, Item::Option("first_person"));
    let view = s.menu.shown.clone().unwrap();
    let row = view.selected;
    let find = |view: &SettingsView, target| {
        let size = larp_overlay::settings::SIZE;
        (0..size.height as i32).step_by(8).flat_map(|y| (0..size.width as i32).step_by(8).map(move |x| Point::new(x as f32, y as f32)))
            .find(|&p| view.target(p) == Some(target)).unwrap()
    };
    let now = Instant::now();
    // Over another row: it is selected. A still pointer does nothing.
    let other = if row > view.top { row - 1 } else { row + 1 };
    let hover = Pointer { moved: true, ..Pointer::default() };
    assert!(!mouse::handle(&mut s, Pointer::default(), find(&view, Target::Row(other)), now));
    assert!(mouse::handle(&mut s, hover, find(&view, Target::Row(other)), now));
    assert_eq!(s.menu.selected(), Some(s.menu.items[other]));
    // With a row open, only a click on another one leaves it.
    s.menu.editing = true;
    assert!(!mouse::handle(&mut s, hover, find(&view, Target::Row(row)), now));
    assert!(s.menu.editing && s.menu.selected() == Some(s.menu.items[other]));
    s.menu.editing = false;
    // A click on the value's right half is the next one, on the left half the one before.
    let click = Pointer { pressed: true, released: true, ..Pointer::default() };
    for (target, saved) in [(Target::Next(row), "first_person = on"), (Target::Previous(row), "first_person = off")] {
        assert!(mouse::handle(&mut s, click, find(&view, target), now));
        assert!(change::flush(&mut s));
        assert!(std::fs::read_to_string(&s.path).unwrap().contains(saved), "{saved}");
    }
    // The wheel moves the list by three rows, within it.
    let at = find(&view, Target::Row(row));
    s.menu.shown.as_mut().unwrap().top = 0;
    s.menu.positions[0].top = 0;
    let wheel = |wheel| Pointer { wheel, ..Pointer::default() };
    assert!(!mouse::handle(&mut s, wheel(-1), at, now));
    assert!(mouse::handle(&mut s, wheel(1), at, now));
    assert_eq!(s.menu.positions[0].top, 3);
    assert!(mouse::handle(&mut s, wheel(99), at, now));
    assert_eq!(s.menu.positions[0].top, view.top_most());
    assert!(mouse::handle(&mut s, click, find(&view, Target::Tab(2)), now));
    assert_eq!(s.menu.page, 2);
    std::fs::remove_file(s.path).unwrap();
}

#[test]
fn another_row_is_not_edited_when_the_change_before_it_is_not_saved() {
    if !isolated(&[]) { return }
    let mut s = menu_with_options();
    let parent = std::env::temp_dir().join(format!("larp-menu-unsaved-{}", std::process::id()));
    std::fs::write(&parent, "").unwrap();
    s.path = parent.join("settings.ini"); // A file as its parent: no save succeeds.
    let switch = Item::Option("first_person");
    select(&mut s, Tab::Picture, switch);
    press(&mut s, CONFIRM);
    press(&mut s, RIGHT);
    assert!(s.menu.pending.is_some());
    press(&mut s, CONFIRM);
    assert_eq!(s.menu.selected(), Some(switch));
    assert!(s.menu.status.as_ref().unwrap().problem && s.menu.pending.is_none());
    std::fs::remove_file(parent).unwrap();
}
