// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::{self, ErrorKind};

use serde::{Deserialize, Serialize};
use specta::Type;

/// How the user fits the game to themselves (docs/specs/settings.md). The
/// defaults are the ones of the spec.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct Settings {
    /// The tag of the language, such as `pt-BR`. Nothing follows the system,
    /// also after the data folder moves to a computer in another language.
    pub language: Option<String>,
    /// The colours of the whole game.
    pub theme: ThemeChoice,
    /// How every OVR shows its colour.
    pub ovr_look: OvrLook,
}

/// The colours of the whole game.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    /// Light or dark, as the system says.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

/// How every OVR shows its colour.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum OvrLook {
    /// The number has the colour.
    #[default]
    Numbers,
    /// The number is on a tile of the colour.
    Tiles,
}

/// The settings when the game starts.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct SettingsAtStart {
    /// The settings to use.
    pub settings: Settings,
    /// Set when the file was broken, and the settings are the defaults.
    pub broken: Option<BrokenSettings>,
}

/// A settings file that the game couldn't read.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct BrokenSettings {
    /// What the file is called now, so the user can still repair it.
    pub kept_as: String,
}

/// Why the settings are not in the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum NotSaved {
    /// The disk has no space left.
    Full,
    /// Anything else, such as a folder that became protected.
    Refused,
}

impl From<&io::Error> for NotSaved {
    fn from(error: &io::Error) -> Self {
        if matches!(
            error.kind(),
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded
        ) {
            Self::Full
        } else {
            Self::Refused
        }
    }
}

/// The settings are there, but can't be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unreadable;

/// Where the settings are kept, such as a file.
pub trait SettingsStore {
    /// Reads the settings, or nothing when none were saved yet.
    ///
    /// # Errors
    ///
    /// Returns an error if they are there but can't be read.
    fn read(&self) -> Result<Option<Settings>, Unreadable>;

    /// Moves settings that can't be read out of the way of new ones, and
    /// returns their name from now on.
    fn put_aside(&self) -> String;

    /// Replaces the settings.
    ///
    /// # Errors
    ///
    /// Returns an error if they can't be written. The old ones are then still
    /// whole.
    fn save(&self, settings: Settings) -> Result<(), NotSaved>;
}

/// The settings to start the game with. Broken ones never stop it: the
/// defaults take their place, and the user can still repair the old ones.
#[must_use]
pub fn settings_at_start(store: &impl SettingsStore) -> SettingsAtStart {
    match store.read() {
        Ok(saved) => SettingsAtStart {
            settings: saved.unwrap_or_default(),
            broken: None,
        },
        Err(Unreadable) => SettingsAtStart {
            settings: Settings::default(),
            broken: Some(BrokenSettings {
                kept_as: store.put_aside(),
            }),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::io::{Error, ErrorKind};

    use super::{NotSaved, OvrLook, Settings, SettingsStore, ThemeChoice, Unreadable};
    use super::{SettingsAtStart, settings_at_start};

    /// Answers once with what it has.
    struct Memory {
        saved: Cell<Result<Option<Settings>, Unreadable>>,
        was_put_aside: Cell<bool>,
    }

    impl SettingsStore for Memory {
        fn read(&self) -> Result<Option<Settings>, Unreadable> {
            self.saved.replace(Ok(None))
        }

        fn put_aside(&self) -> String {
            self.was_put_aside.set(true);
            "old".to_owned()
        }

        fn save(&self, settings: Settings) -> Result<(), NotSaved> {
            self.saved.set(Ok(Some(settings)));
            Ok(())
        }
    }

    fn start(saved: Result<Option<Settings>, Unreadable>) -> (SettingsAtStart, bool) {
        let store = Memory {
            saved: Cell::new(saved),
            was_put_aside: Cell::new(false),
        };
        (settings_at_start(&store), store.was_put_aside.get())
    }

    #[test]
    fn the_first_start_has_the_defaults_of_the_spec() {
        let (now, was_put_aside) = start(Ok(None));
        assert_eq!(now.settings.language, None);
        assert_eq!(now.settings.theme, ThemeChoice::System);
        assert_eq!(now.settings.ovr_look, OvrLook::Numbers);
        assert_eq!(now.broken, None);
        assert!(!was_put_aside);
    }

    /// spec: SETT-005
    #[test]
    fn broken_settings_give_way_to_the_defaults_and_are_kept() {
        let (now, was_put_aside) = start(Err(Unreadable));
        assert_eq!(now.settings, Settings::default());
        assert_eq!(now.broken.unwrap().kept_as, "old");
        assert!(was_put_aside);
    }

    #[test]
    fn a_full_disk_has_its_own_reason() {
        for (kind, reason) in [
            (ErrorKind::StorageFull, NotSaved::Full),
            (ErrorKind::QuotaExceeded, NotSaved::Full),
            (ErrorKind::PermissionDenied, NotSaved::Refused),
        ] {
            assert_eq!(NotSaved::from(&Error::from(kind)), reason);
        }
    }
}
