// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Saves that leave the game or come from another device. Both are whole copies,
//! so what a save holds never changes on the way.

use std::fs::{self, File};
use std::io::{self, ErrorKind, Seek};
use std::path::{Path, PathBuf};

use app::{BrokenSave, Imported, NotExported, NotImported, NotSaved, career_id, check_save};
use tempfile::{NamedTempFile, TempPath};

use crate::file::has_our_mark;
use crate::saves::{file_name, id, ours};
use crate::{SaveError, SaveFile, Saves, Stamp};

/// Every copy but the last one is damaged, so nobody needs more.
const MOST_COPIES: u32 = 99;

impl Saves {
    /// Copies a save to a file outside the game, also a damaged one. The user has
    /// already agreed to replace a file that is there.
    ///
    /// # Errors
    ///
    /// Returns the reason if there is no whole copy. Then nothing was replaced.
    pub fn export(&self, id: &str, target: &Path) -> Result<(), NotExported> {
        let refused = |error: &SaveError| NotExported::from(NotSaved::from(error));
        let source = self.find(id).map_err(|error| refused(&error))?;
        let folder = target.parent().unwrap_or(Path::new("."));
        // Another save there would be lost, and a copy would be there twice.
        if is_same(folder, &self.folder) {
            return Err(NotExported::OwnFolder);
        }
        // Nothing may write to the save until the copy is whole.
        let _open = self.open();
        File::open(source)
            .and_then(|mut source| copy(&mut source, folder))
            .and_then(|draft| draft.persist(target).map_err(|error| error.error))
            .map_err(|error| NotSaved::from(&error).into())
    }

    /// Copies a save from outside into the folder. One that is already there, and
    /// that can be read, is not copied again.
    ///
    /// # Errors
    ///
    /// Returns the reason if the game can't use the file, which stays as it was.
    pub fn import(&self, file: &Path) -> Result<Imported, NotImported> {
        let refused = |error: io::Error| NotImported::from(NotSaved::from(&error));
        let mut source = File::open(file).map_err(refused)?;
        if !has_our_mark(&mut source).map_err(refused)? {
            return Err(NotImported::NotASave);
        }
        source.rewind().map_err(refused)?;
        fs::create_dir_all(&self.folder).map_err(refused)?;
        let draft = copy(&mut source, &self.folder).map_err(refused)?;
        let save = SaveFile::open(&draft).map_err(why)?;
        let stamp = check(save).map_err(|BrokenSave { detail }| NotImported::Damaged { detail })?;

        let (save, is_new) = match self.same(stamp).map_err(why)? {
            Some(there) => (there, false),
            None => (self.keep(draft, stamp).map_err(refused)?, true),
        };
        self.resume_if_idle();
        Ok(Imported {
            career: career_id(stamp.career),
            save: id(&save),
            is_new,
        })
    }

    /// Looks for a save of the same career and time. A damaged one doesn't count,
    /// so the user can bring back a good copy of it.
    fn same(&self, stamp: Stamp) -> Result<Option<PathBuf>, SaveError> {
        for (file, save) in ours(&self.folder)? {
            let found = save.map_err(BrokenSave::from).and_then(check);
            if found == Ok(stamp) {
                return Ok(Some(file));
            }
        }
        Ok(None)
    }

    fn keep(&self, draft: TempPath, stamp: Stamp) -> io::Result<PathBuf> {
        let mut names = (1..=MOST_COPIES).map(|copy| self.folder.join(file_name(stamp, copy)));
        let file = names
            .find(|file| !file.exists())
            .ok_or(ErrorKind::AlreadyExists)?;
        draft
            .persist_noclobber(&file)
            .map_err(|error| error.error)?;
        Ok(file)
    }
}

/// Reads what a career needs, and says which save it is.
fn check(mut save: SaveFile) -> Result<Stamp, BrokenSave> {
    check_save(&mut save)?;
    save.summary()?;
    Ok(save.stamp()?)
}

/// A whole copy in this folder, which goes away unless it gets a name.
pub(crate) fn copy(source: &mut File, folder: &Path) -> io::Result<TempPath> {
    let mut draft = NamedTempFile::new_in(folder)?;
    io::copy(source, &mut draft)?;
    draft.as_file().sync_all()?;
    Ok(draft.into_temp_path())
}

fn is_same(one: &Path, other: &Path) -> bool {
    matches!((one.canonicalize(), other.canonicalize()), (Ok(one), Ok(other)) if one == other)
}

fn why(error: SaveError) -> NotImported {
    match error {
        SaveError::NotASave { .. } => NotImported::NotASave,
        SaveError::OtherVersion { is_newer: true, .. } => NotImported::Newer,
        SaveError::OtherVersion { .. } => NotImported::OtherVersion,
        error @ (SaveError::NotCreated { .. }
        | SaveError::NotFound { .. }
        | SaveError::NotDeleted { .. }
        | SaveError::NotOpened { .. }
        | SaveError::NoTables(_)
        | SaveError::Refused(_)
        | SaveError::BadValue { .. }) => NotImported::Damaged {
            detail: BrokenSave::from(error).detail,
        },
    }
}
