//! The rows in F10. The game definitions own the values and how they apply. AURA: the three pages of
//! before 0.8.0, every option in its table's order, with its own name and text.

use larp_game::settings::Page;

use super::controls::Id;
use crate::modules::gameinput::mnk;
use crate::settings::definitions;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tab {
    Picture,
    Untested,
    Controls,
}

impl Tab {
    pub(super) const ALL: [Tab; 3] = [Self::Picture, Self::Untested, Self::Controls];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Picture => "Picture",
            Self::Untested => "Untested",
            Self::Controls => "Controls",
        }
    }

    /// The line over the page's rows.
    pub(super) fn note(self) -> &'static str {
        match self {
            Self::Picture => "Read in the title's code.",
            Self::Untested => "Read by the title; their effect on this host is not known.",
            Self::Controls => "Mouse, keyboard and keys, kept in bindings.ini.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Option(&'static str),
    Control(Id),
}

const CONTROLS: [Id; 10] = [
    Id::AimSensitivity, Id::StickSensitivity, Id::InvertY, Id::SprintMode, Id::KeyboardDriving,
    Id::VehicleAutoCenter, Id::NativeActions, Id::WheelWeaponSwitch, Id::AutoPadLayout, Id::PromptStyle,
];

pub(super) fn items(tab: Tab) -> Vec<Item> {
    let options = |page| definitions().filter(move |s| s.page == page && !s.ini_only()).map(|s| Item::Option(s.key));
    match tab {
        Tab::Picture => options(Page::Picture).chain([Id::ExportSettings, Id::ImportSettings].map(Item::Control)).collect(),
        Tab::Untested => options(Page::Untested).collect(),
        Tab::Controls => CONTROLS.into_iter().chain((0..mnk::CONTROLS.len()).map(Id::Bind))
            .chain([Id::ResetDefaults]).map(Item::Control).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::controls;

    #[test]
    fn every_setting_and_control_appears_once_with_a_name_that_fits() {
        let mut seen = Vec::new();
        for tab in Tab::ALL {
            for item in items(tab) {
                assert!(!seen.contains(&item), "{item:?} twice");
                seen.push(item);
                let (label, about) = match item {
                    Item::Option(key) => definitions().find(|s| s.key == key).map(|s| (s.label, s.about)).unwrap(),
                    Item::Control(id) => controls::words(id),
                };
                assert!((1..=31).contains(&label.chars().count()), "{tab:?}: {label}");
                assert!(!about.is_empty(), "{label}");
            }
        }
        assert!(definitions().all(|s| s.ini_only() || seen.contains(&Item::Option(s.key))));
        assert_eq!(seen.len(), definitions().count() + CONTROLS.len() + mnk::CONTROLS.len() + 3);
    }
}
