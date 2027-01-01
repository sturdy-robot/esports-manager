// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Saves that leave the game or come from another device.

use serde::Serialize;
use specta::Type;

use crate::NotSaved;

/// A save that came from a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct Imported {
    /// The id of its career, as in [`crate::SavedCareer`].
    pub career: String,
    /// The id of the save.
    pub save: String,
    /// Whether the game didn't have it yet.
    pub is_new: bool,
}

/// Why a file wasn't imported. The file is as it was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum NotImported {
    /// Another program made it.
    NotASave,
    /// A newer version of the game made it.
    Newer,
    /// Another version of the game made it, and it isn't newer.
    OtherVersion,
    /// It can't be read.
    Damaged {
        /// What is wrong, in English, for a bug report.
        detail: String,
    },
    /// The disk has no space left.
    Full,
    /// The system didn't let the game read the file or write the copy.
    Refused,
}

/// Why a save wasn't exported. Nothing was replaced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum NotExported {
    /// The place is the folder of the game's own saves.
    OwnFolder,
    /// The disk has no space left.
    Full,
    /// The system didn't let the game write there.
    Refused,
}

impl From<NotSaved> for NotExported {
    fn from(reason: NotSaved) -> Self {
        match reason {
            NotSaved::Full => Self::Full,
            NotSaved::Refused => Self::Refused,
        }
    }
}

impl From<NotSaved> for NotImported {
    fn from(reason: NotSaved) -> Self {
        match reason {
            NotSaved::Full => Self::Full,
            NotSaved::Refused => Self::Refused,
        }
    }
}

/// A file name that every system accepts, from a text such as "Rafa Moraes, LAS
/// Grandes, 10 February 2027".
#[must_use]
pub fn save_file_name(text: &str) -> String {
    let name: String = text
        .chars()
        // Fluent puts these around what it fills in. They show nothing.
        .filter(|letter| !matches!(letter, '\u{2066}'..='\u{2069}' | '\u{200e}' | '\u{200f}'))
        .map(|letter| {
            let is_banned = letter.is_control() || r#"/\:*?"<>|"#.contains(letter);
            if is_banned { ' ' } else { letter }
        })
        .collect();
    let name = name.trim_matches(|letter: char| letter.is_whitespace() || letter == '.');
    let name = if name.is_empty() {
        "eSports Manager"
    } else {
        name
    };
    format!("{name}.sqlite")
}

#[cfg(test)]
mod tests {
    use super::{NotExported, NotImported, save_file_name};
    use crate::NotSaved;

    #[test]
    fn a_file_name_works_on_every_system() {
        for (text, name) in [
            (
                "\u{2068}Rafa Moraes\u{2069}, \u{2068}LAS Grandes\u{2069}",
                "Rafa Moraes, LAS Grandes.sqlite",
            ),
            ("../../etc/A:B\n", "etc A B.sqlite"),
            ("São João?", "São João.sqlite"),
            (" .. ", "eSports Manager.sqlite"),
        ] {
            assert_eq!(save_file_name(text), name);
        }
    }

    #[test]
    fn a_full_disk_says_so() {
        assert_eq!(NotExported::from(NotSaved::Full), NotExported::Full);
        assert_eq!(NotExported::from(NotSaved::Refused), NotExported::Refused);
        assert_eq!(NotImported::from(NotSaved::Full), NotImported::Full);
        assert_eq!(NotImported::from(NotSaved::Refused), NotImported::Refused);
    }
}
