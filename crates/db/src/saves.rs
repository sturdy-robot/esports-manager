// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::ffi::OsStr;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use app::{BrokenSave, Careers, CoachPicture, NotSaved, Now, World};
use domain::Coach;

use crate::{Beginning, SaveError, SaveFile, Stamp};

const END: &str = "sqlite";

/// The folder with every save, and the career in progress.
pub struct Saves {
    folder: PathBuf,
    /// Asks the outside world for the time and for new random numbers. Game
    /// code can't (ADR 0005).
    stamp: fn() -> io::Result<Stamp>,
    open: Mutex<Result<Option<SaveFile>, BrokenSave>>,
}

impl Saves {
    /// Opens the save that was made last. The folder doesn't have to exist.
    #[must_use]
    pub fn resume(folder: PathBuf, stamp: fn() -> io::Result<Stamp>) -> Self {
        let last = last(&folder).map_err(BrokenSave::from);
        Self {
            folder,
            stamp,
            open: Mutex::new(last),
        }
    }

    /// Asks the career in progress for something, or returns nothing outside one.
    ///
    /// # Errors
    ///
    /// Returns an error if the save is damaged, or if there are only saves that
    /// can't be opened.
    pub fn ask<T>(
        &self,
        query: impl FnOnce(&mut SaveFile) -> Result<T, BrokenSave>,
    ) -> Result<Option<T>, BrokenSave> {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        match &mut *open {
            Ok(save) => save.as_mut().map(query).transpose(),
            Err(broken) => Err(broken.clone()),
        }
    }

    fn create(
        &self,
        world: &World,
        coach: &Coach,
        picture: &CoachPicture,
        now: &Now,
    ) -> Result<SaveFile, SaveError> {
        let not_created = |source| SaveError::NotCreated {
            file: self.folder.clone(),
            source,
        };
        fs::create_dir_all(&self.folder).map_err(not_created)?;
        let stamp = (self.stamp)().map_err(not_created)?;
        let name = format!("{:016x}-{}.{END}", stamp.career, stamp.made);
        let beginning = Beginning {
            stamp,
            coach,
            picture,
            now,
        };
        SaveFile::create(&self.folder.join(name), world, beginning)
    }
}

impl Careers for Saves {
    fn begin(
        &self,
        world: &World,
        coach: &Coach,
        picture: &CoachPicture,
        now: &Now,
    ) -> Result<(), NotSaved> {
        let save = self.create(world, coach, picture, now);
        let save = save.map_err(|error| NotSaved::from(&error))?;
        *self.open.lock().unwrap_or_else(PoisonError::into_inner) = Ok(Some(save));
        Ok(())
    }
}

/// The save that was made last. The time is inside each save, because the times
/// of the files change when someone copies the folder. A save that can't be
/// opened never hides the others, and is an error only if there are no others.
fn last(folder: &Path) -> Result<Option<SaveFile>, SaveError> {
    let mut last: Option<(i64, SaveFile)> = None;
    let mut problem = None;
    for file in files(folder)? {
        match made(&file) {
            Ok((made, save)) => {
                if last.as_ref().is_none_or(|(newest, _)| made > *newest) {
                    last = Some((made, save));
                }
            }
            Err(error) => problem = Some(error),
        }
    }
    match (last, problem) {
        (Some((_, save)), _) => Ok(Some(save)),
        (None, Some(problem)) => Err(problem),
        (None, None) => Ok(None),
    }
}

fn made(file: &Path) -> Result<(i64, SaveFile), SaveError> {
    let mut save = SaveFile::open(file)?;
    Ok((save.stamp()?.made, save))
}

fn files(folder: &Path) -> Result<Vec<PathBuf>, SaveError> {
    let not_read = |source| SaveError::NotFound {
        file: folder.to_owned(),
        source,
    };
    let entries = match fs::read_dir(folder) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries.map_err(not_read)?,
    };
    let mut files = Vec::new();
    for entry in entries {
        let file = entry.map_err(not_read)?.path();
        if file.extension() == Some(OsStr::new(END)) {
            files.push(file);
        }
    }
    // Systems list a folder in different orders.
    files.sort();
    Ok(files)
}
