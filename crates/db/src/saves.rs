// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use app::{
    BrokenSave, Careers, CoachPicture, KeptSave, NotSaved, Now, World, check_save,
    first_characters, first_draws,
};
use domain::{Coach, Name};

use crate::{Beginning, SaveError, SaveFile, Stamp};

const END: &str = "sqlite";

/// The folder with every save, and the career in progress.
pub struct Saves {
    pub(crate) folder: PathBuf,
    /// Asks the outside world for the time and for new random numbers. Game
    /// code can't (ADR 0005).
    pub(crate) stamp: fn() -> io::Result<Stamp>,
    open: Mutex<Result<Option<Open>, BrokenSave>>,
}

/// The career in progress.
pub(crate) struct Open {
    pub(crate) file: PathBuf,
    pub(crate) save: SaveFile,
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
        match &mut *self.open() {
            Ok(open) => open.as_mut().map(|open| query(&mut open.save)).transpose(),
            Err(broken) => Err(broken.clone()),
        }
    }

    /// Every save of this game, in the order of their files' names.
    ///
    /// # Errors
    ///
    /// Returns an error if the folder can't be read.
    pub fn list(&self) -> Result<Vec<KeptSave>, BrokenSave> {
        let kept = ours(&self.folder)?
            .into_iter()
            .map(|(file, save)| KeptSave {
                id: id(&file),
                summary: save
                    .and_then(|mut save| save.summary())
                    .map_err(BrokenSave::from),
            });
        Ok(kept.collect())
    }

    /// Makes a save the career in progress. A damaged one changes nothing.
    ///
    /// # Errors
    ///
    /// Returns an error if the save is damaged or gone.
    pub fn load(&self, id: &str) -> Result<(), BrokenSave> {
        let file = self.find(id)?;
        let mut save = SaveFile::open(&file)?;
        check_save(&mut save)?;
        *self.open() = Ok(Some(Open { file, save }));
        Ok(())
    }

    /// Gives a save the user's own name, so it isn't automatic any more.
    ///
    /// # Errors
    ///
    /// Returns the reason if the save keeps its old name.
    pub fn rename(&self, id: &str, name: &Name) -> Result<(), NotSaved> {
        self.find(id)
            .and_then(|file| SaveFile::open(&file)?.rename(name))
            .map_err(|error| NotSaved::from(&error))
    }

    /// Deletes these saves for good. One that is already gone is no problem. If
    /// the career in progress was among them, the newest save left replaces it.
    ///
    /// # Errors
    ///
    /// Returns an error if a save can't be deleted. The ones after it stay.
    pub fn delete(&self, ids: &[String]) -> Result<(), BrokenSave> {
        let mut files = Vec::new();
        for (file, _) in ours(&self.folder)? {
            if ids.contains(&id(&file)) {
                files.push(file);
            }
        }
        let mut open = self.open();
        let goes_on = matches!(&*open, Ok(Some(open)) if !files.contains(&open.file));
        if !goes_on {
            // Windows doesn't delete a file that is open.
            *open = Ok(None);
        }
        let deleted = files.into_iter().try_for_each(|file| {
            fs::remove_file(&file).map_err(|source| SaveError::NotDeleted { file, source })
        });
        if !goes_on {
            *open = last(&self.folder).map_err(BrokenSave::from);
        }
        Ok(deleted?)
    }

    /// Opens the newest save if no career is in progress.
    pub(crate) fn resume_if_idle(&self) {
        let mut open = self.open();
        if !matches!(&*open, Ok(Some(_))) {
            *open = last(&self.folder).map_err(BrokenSave::from);
        }
    }

    pub(crate) fn open(&self) -> MutexGuard<'_, Result<Option<Open>, BrokenSave>> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Looks for the save in the folder, so an id can't point anywhere else.
    pub(crate) fn find(&self, wanted: &str) -> Result<PathBuf, SaveError> {
        let file = files(&self.folder)?
            .into_iter()
            .find(|file| id(file) == wanted);
        file.ok_or_else(|| SaveError::NotFound {
            file: wanted.into(),
            source: ErrorKind::NotFound.into(),
        })
    }

    fn create(
        &self,
        world: &World,
        coach: &Coach,
        picture: &CoachPicture,
        now: &Now,
    ) -> Result<Open, SaveError> {
        let not_created = |source| SaveError::NotCreated {
            file: self.folder.clone(),
            source,
        };
        fs::create_dir_all(&self.folder).map_err(not_created)?;
        let stamp = (self.stamp)().map_err(not_created)?;
        let file = self.folder.join(file_name(stamp, 1));
        let none = BTreeSet::new();
        let background = world.backgrounds.get(&coach.background);
        let effects = background.map_or(&none, |background| &background.effects);
        let beginning = Beginning {
            stamp,
            coach,
            picture,
            now,
            draws: &first_draws(world, stamp.seed),
            characters: &first_characters(world, effects, now, stamp.seed),
        };
        let save = SaveFile::create(&file, world, beginning)?;
        Ok(Open { file, save })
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
        let open = self.create(world, coach, picture, now);
        let open = open.map_err(|error| NotSaved::from(&error))?;
        *self.open() = Ok(Some(open));
        Ok(())
    }
}

/// The save that was made last. The time is inside each save, because the times
/// of the files change when someone copies the folder. A save that can't be
/// opened never hides the others, and is an error only if there are no others.
fn last(folder: &Path) -> Result<Option<Open>, SaveError> {
    let mut last: Option<(i64, Open)> = None;
    let mut problem = None;
    for (file, save) in ours(folder)? {
        match save.and_then(|mut save| Ok((save.stamp()?.made, save))) {
            Ok((made, save)) => {
                if last.as_ref().is_none_or(|(newest, _)| made > *newest) {
                    last = Some((made, Open { file, save }));
                }
            }
            Err(error) => problem = Some(error),
        }
    }
    match (last, problem) {
        (Some((_, open)), _) => Ok(Some(open)),
        (None, Some(problem)) => Err(problem),
        (None, None) => Ok(None),
    }
}

/// A file, and its save if that opens.
pub(crate) type Found = (PathBuf, Result<SaveFile, SaveError>);

/// Every save of this game, also the ones that don't open. A file of another
/// program is not ours to show or delete.
pub(crate) fn ours(folder: &Path) -> Result<Vec<Found>, SaveError> {
    let saves = files(folder)?.into_iter().filter_map(|file| {
        let save = SaveFile::open(&file);
        let is_ours = !matches!(save, Err(SaveError::NotASave { .. })) || has_our_name(&file);
        is_ours.then_some((file, save))
    });
    Ok(saves.collect())
}

/// The second copy of a save is only there when the first one is damaged.
pub(crate) fn file_name(stamp: Stamp, copy: u32) -> String {
    let Stamp { career, made, .. } = stamp;
    if copy == 1 {
        format!("{career:016x}-{made}.{END}")
    } else {
        format!("{career:016x}-{made}-{copy}.{END}")
    }
}

/// Whether only this game would name a file like that. It tells a save whose
/// first bytes are damaged from a file of another program.
fn has_our_name(file: &Path) -> bool {
    career_of(file).is_some()
}

/// The career and the time in the name of a save, without opening it.
pub(crate) fn career_of(file: &Path) -> Option<(u64, i64)> {
    let (career, rest) = file.file_stem()?.to_str()?.split_once('-')?;
    let is_ours = career.len() == 16 && career.chars().all(|digit| digit.is_ascii_hexdigit());
    let numbers: Result<Vec<i64>, _> = rest.split('-').map(str::parse).collect();
    let made = *numbers.ok()?.first()?;
    let career = u64::from_str_radix(career, 16).ok()?;
    is_ours.then_some((career, made))
}

/// What the page calls a save. It never becomes a path again.
pub(crate) fn id(file: &Path) -> String {
    let name = file.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

pub(crate) fn files(folder: &Path) -> Result<Vec<PathBuf>, SaveError> {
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
