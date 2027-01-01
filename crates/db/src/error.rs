// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::error::Error;
use std::io;
use std::path::PathBuf;

use app::{BrokenSave, NotSaved};
use diesel::ConnectionError;

/// Why a save can't be used.
#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    /// The game can't write a new file there.
    #[error("can't create `{}`", file.display())]
    NotCreated {
        /// The file.
        file: PathBuf,
        /// What the system said.
        source: io::Error,
    },
    /// The file isn't there, or the system doesn't let the game read it.
    #[error("can't find `{}`", file.display())]
    NotFound {
        /// The file.
        file: PathBuf,
        /// What the system said.
        source: io::Error,
    },
    /// The system doesn't let the game delete the file.
    #[error("can't delete `{}`", file.display())]
    NotDeleted {
        /// The file.
        file: PathBuf,
        /// What the system said.
        source: io::Error,
    },
    /// `SQLite` can't open the file.
    #[error("can't open `{}`", file.display())]
    NotOpened {
        /// The file.
        file: PathBuf,
        /// What `SQLite` said.
        source: ConnectionError,
    },
    /// Another program made the file.
    #[error("`{}` isn't a save of this game", file.display())]
    NotASave {
        /// The file.
        file: PathBuf,
    },
    /// Another version of the game made the save, with other tables.
    #[error("`{}` is from another version of the game", file.display())]
    OtherVersion {
        /// The file.
        file: PathBuf,
        /// Whether it has every table of this version, and then more.
        is_newer: bool,
    },
    /// The tables couldn't be made or listed.
    #[error("can't prepare the tables")]
    NoTables(#[source] Box<dyn Error + Send + Sync>),
    /// `SQLite` refused to read or write.
    #[error("can't use the save")]
    Refused(#[from] diesel::result::Error),
    /// A value that the game never writes.
    #[error("`{value}` can't be the {what} of {of}")]
    BadValue {
        /// The value in the file.
        value: String,
        /// What it should be, such as "birth date".
        what: &'static str,
        /// Whose it is, such as `player:pavio`.
        of: String,
    },
}

/// What `SQLite` says when a write doesn't fit. Diesel has no kind for it, and
/// the game comes with its own `SQLite`, so the words don't change.
const FULL: &str = "database or disk is full";

impl From<&SaveError> for NotSaved {
    fn from(error: &SaveError) -> Self {
        let mut cause: Option<&dyn Error> = Some(error);
        while let Some(error) = cause {
            if let Some(system) = error.downcast_ref::<io::Error>() {
                return Self::from(system);
            }
            if error.to_string().contains(FULL) {
                return Self::Full;
            }
            cause = error.source();
        }
        Self::Refused
    }
}

impl From<SaveError> for BrokenSave {
    fn from(error: SaveError) -> Self {
        let mut detail = error.to_string();
        let mut source = error.source();
        while let Some(cause) = source {
            detail = format!("{detail}: {cause}");
            source = cause.source();
        }
        Self { detail }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Error, ErrorKind};

    use app::NotSaved;
    use diesel::connection::SimpleConnection;
    use diesel::{Connection, SqliteConnection};

    use super::SaveError;

    #[test]
    fn a_full_disk_has_its_own_reason() {
        let mut connection = SqliteConnection::establish(":memory:").unwrap();
        let too_much = "PRAGMA max_page_count = 1; CREATE TABLE a (b); CREATE TABLE c (d);";
        let full = SaveError::from(connection.batch_execute(too_much).unwrap_err());
        assert_eq!(NotSaved::from(&full), NotSaved::Full);
        let nested = SaveError::NoTables(Box::new(full));
        assert_eq!(NotSaved::from(&nested), NotSaved::Full);
    }

    #[test]
    fn the_system_can_say_why_too() {
        let not_created = |kind| SaveError::NotCreated {
            file: "a.sqlite".into(),
            source: Error::from(kind),
        };
        for (kind, expected) in [
            (ErrorKind::StorageFull, NotSaved::Full),
            (ErrorKind::PermissionDenied, NotSaved::Refused),
        ] {
            assert_eq!(NotSaved::from(&not_created(kind)), expected);
        }
        let other = SaveError::NotASave {
            file: "a.sqlite".into(),
        };
        assert_eq!(NotSaved::from(&other), NotSaved::Refused);
    }
}
