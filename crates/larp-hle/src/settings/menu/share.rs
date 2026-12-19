//! AURA: "Export settings" and "Import settings": the menu's settings and the controls to
//! [`FILE`] beside `settings.ini`, and back from it.

use super::*;
use crate::modules::gameinput::mnk;
use larp_game::settings::Setting;

const FILE: &str = "larp-settings-export.ini";

fn path(s: &State) -> std::path::PathBuf {
    s.path.with_file_name(FILE)
}

/// Writes the options' values that are not the default, and the controls.
pub(super) fn export(s: &State) -> Result<String, String> {
    let mut out = String::from(
        "; F10 settings and controls, exported. F10 > Graphics > Import settings reads this file\n\
         ; when it lies beside settings.ini.\n[larp-settings]\nformat = larp-settings\nversion = 1\n\n[settings]\n",
    );
    let mut settings = 0;
    for opt in &s.opts {
        if let Some(i) = opt.wanted {
            out.push_str(&format!("{} = {}\n", opt.def.key, opt.def.choices[i].text));
            settings += 1;
        }
    }
    out.push_str("\n[controls]\n");
    let mut controls = 0;
    if let Some(text) = mnk::bindings_path().and_then(|p| std::fs::read_to_string(p).ok()) {
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with(['#', ';', '[']) || !line.contains('=') {
                continue;
            }
            out.push_str(line);
            out.push('\n');
            controls += 1;
        }
    }
    let path = path(s);
    crate::settings::read_settings(&path)
        .and_then(|previous| crate::settings::save(&path, previous.as_deref(), &out))
        .map(|()| format!("Exported {settings} settings and {controls} controls."))
        .map_err(|e| format!("Not exported to {FILE} ({e})."))
}

/// What an exported file asks for: the options by their place in `s.opts` with the choice, the
/// controls, and how many settings are unknown or have an unknown value.
type Read = (Vec<(usize, Option<usize>)>, Vec<(String, String)>, usize);

fn parse(text: &str, defs: &[&Setting]) -> Read {
    let (mut section, mut settings, mut controls, mut skipped) = (String::new(), Vec::new(), Vec::new(), 0);
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with([';', '#']) {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.trim().to_ascii_lowercase();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        let (key, value) = (key.trim(), value.trim());
        match section.as_str() {
            "settings" => {
                let found = defs.iter().position(|d| d.key.eq_ignore_ascii_case(key)).and_then(|o| {
                    if value.eq_ignore_ascii_case("default") {
                        return Some((o, None));
                    }
                    defs[o].choices.iter().position(|c| c.text.eq_ignore_ascii_case(value)).map(|i| (o, Some(i)))
                });
                match found {
                    Some(choice) => settings.push(choice),
                    None => skipped += 1,
                }
            }
            "controls" => controls.push((key.to_owned(), value.to_owned())),
            _ => {}
        }
    }
    (settings, controls, skipped)
}

/// Each setting through the menu's own change, the controls in one write.
pub(super) fn import(s: &mut State) -> Result<String, String> {
    let Ok(text) = std::fs::read_to_string(path(s)) else {
        return Err(format!("No {FILE} beside settings.ini to import."));
    };
    let defs: Vec<&Setting> = s.opts.iter().map(|o| o.def).collect();
    let (settings, controls, mut skipped) = parse(&text, &defs);
    let mut taken = 0;
    for (o, to) in settings {
        change::change(s, o, to);
        if s.opts[o].wanted == to { taken += 1 } else { skipped += 1 }
    }
    let controls = if controls.is_empty() { 0 } else { mnk::import_bindings(&controls)? };
    Ok(format!("Imported {taken} settings and {controls} controls ({skipped} left out)."))
}

#[test]
fn an_exported_file_is_read_back_and_unknown_lines_are_counted() {
    let defs: Vec<&Setting> = larp_game::settings::SETTINGS.iter().collect();
    let at = defs.iter().position(|d| d.key == "room_light_units").unwrap();
    let text = "[larp-settings]\nversion = 1\n[settings]\nroom_light_units = new\nROOM_LIGHT_UNITS = default\n\
                room_light_units = nonsense\nnot_a_setting = 1\n[controls]\nSprint = Shift\n";
    assert_eq!(parse(text, &defs), (vec![(at, Some(1)), (at, None)], vec![("Sprint".into(), "Shift".into())], 2));
}
