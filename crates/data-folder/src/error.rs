// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Why the game has no folder to write in.

use std::io;
use std::path::PathBuf;

use ron::error::SpannedError;

/// Why the game has no folder to write in.
#[derive(Debug, thiserror::Error)]
pub enum FolderError {
    /// The system doesn't say where the program is.
    #[error("can't find the folder of the program")]
    NoProgram(#[source] io::Error),
    /// The file next to the program exists, but can't be read.
    #[error("can't read `{}`", file.display())]
    UnreadableFile {
        /// The file.
        file: PathBuf,
        /// What the system said.
        source: io::Error,
    },
    /// The file next to the program has a mistake.
    #[error("`{}` has a mistake", file.display())]
    BadFile {
        /// The file.
        file: PathBuf,
        /// The mistake and its place.
        source: Box<SpannedError>,
    },
    /// The game can't write to the folder.
    #[error(
        "can't write to `{}`, choose another folder with --data-dir, ESM_DATA_DIR or esm.ron",
        folder.display()
    )]
    NotWritable {
        /// The folder.
        folder: PathBuf,
        /// What the system said.
        source: io::Error,
    },
}
