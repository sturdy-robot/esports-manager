// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::error::Error;
use std::io;
use std::path::PathBuf;

use app::BrokenSave;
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
