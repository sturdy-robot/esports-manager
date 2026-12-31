// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Finds the one folder that holds everything the game writes (ADR 0009), and
//! keeps the settings in it. The desktop app and the CLI use it, so they always agree.

mod error;
mod place;
mod program;
mod settings;

use std::env;
use std::fs;
use std::path::{self, Path, PathBuf};

pub use error::FolderError;
use ron::Options;
use ron::extensions::Extensions;

/// The `data` folder. The game can write in it.
#[derive(Debug)]
pub struct DataFolder(PathBuf);

impl DataFolder {
    /// Finds the folder for this run, and creates it if it is new.
    ///
    /// `option` is what the user gave as `--data-dir`.
    ///
    /// # Errors
    ///
    /// Returns an error if `esm.ron` can't be used, or if the game can't write
    /// to the folder. It never tries another folder instead.
    pub fn find(option: Option<PathBuf>) -> Result<Self, FolderError> {
        let get = |name: &str| env::var_os(name);
        let exe = env::current_exe().map_err(FolderError::NoProgram)?;
        Self::at(&place::choose(option, get, &program::folder(&exe, get))?)
    }

    /// Uses this folder, and creates it if it is new. Android and iOS choose
    /// the folder for an app.
    ///
    /// # Errors
    ///
    /// Returns an error if the game can't write to the folder.
    pub fn at(folder: &Path) -> Result<Self, FolderError> {
        let not_writable = |source| FolderError::NotWritable {
            folder: folder.to_owned(),
            source,
        };
        let whole = path::absolute(folder).map_err(not_writable)?;
        fs::create_dir_all(&whole).map_err(not_writable)?;
        // Permissions don't tell the whole truth, so this writes a real file.
        // It is gone at the end of the line.
        tempfile::tempfile_in(&whole).map_err(not_writable)?;
        Ok(Self(whole))
    }

    /// Where the saves are. The folder may not exist yet.
    #[must_use]
    pub fn saves(&self) -> PathBuf {
        self.0.join("saves")
    }

    /// Where the web view keeps its cache.
    #[must_use]
    pub fn web_view(&self) -> PathBuf {
        self.0.join("webview")
    }
}

/// The world that comes with the game, in a folder next to it (ADR 0009). It may
/// be missing.
///
/// # Errors
///
/// Returns an error if the system doesn't say where the program is.
pub fn base_world() -> Result<PathBuf, FolderError> {
    let exe = env::current_exe().map_err(FolderError::NoProgram)?;
    let program = program::folder(&exe, |name| env::var_os(name));
    Ok(program.join("worlds").join("base"))
}

/// `language: "en"` and not `language: Some("en")`, as in packages (ADR 0003).
fn ron_options() -> Options {
    Options::default().with_default_extension(Extensions::IMPLICIT_SOME)
}
