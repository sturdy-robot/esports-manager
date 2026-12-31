// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Stands in for a career until New Game exists: a save of the sample world, on
//! the day in the approved pictures. A release has none of it.

use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::{fs, io};

use app::{BrokenSave, Now, WorldSource};
use data_folder::DataFolder;
use db::SaveFile;
use packages::Folders;

const SAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../crates/packages/tests/sample"
);

/// The sample save, or nothing where there is no source code, as on a phone.
pub(crate) struct Preview(Mutex<Option<SaveFile>>);

impl Preview {
    /// Makes the sample save again in a development build, so it always has the
    /// newest tables.
    ///
    /// # Errors
    ///
    /// Returns an error if the sample world has a problem, or if the save can't
    /// be written.
    pub(crate) fn load(data: &DataFolder) -> anyhow::Result<Self> {
        Self::make(cfg!(debug_assertions), Path::new(SAMPLE), data)
    }

    fn make(is_development: bool, sample: &Path, data: &DataFolder) -> anyhow::Result<Self> {
        if !is_development || !sample.is_dir() {
            return Ok(Self(Mutex::new(None)));
        }
        let world = Folders(vec![sample.to_owned()])
            .load()
            .map_err(|problems| io::Error::other(format!("{problems:?}")))?;
        let now = Now {
            today: "2027-02-10".parse()?,
            team: "team:jacare"
                .parse()
                .map_err(|_| io::Error::other("no team"))?,
        };
        fs::create_dir_all(data.saves())?;
        let file = data.saves().join("preview.sqlite");
        if file.exists() {
            fs::remove_file(&file)?;
        }
        let save = SaveFile::create(&file, &world, &now)?;
        Ok(Self(Mutex::new(Some(save))))
    }

    /// Asks the save for something, or returns nothing outside a career.
    pub(crate) fn ask<T>(
        &self,
        query: impl FnOnce(&mut SaveFile) -> Result<T, BrokenSave>,
    ) -> Result<Option<T>, BrokenSave> {
        let mut save = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        save.as_mut().map(query).transpose()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use data_folder::DataFolder;
    use tempfile::TempDir;

    use super::{Preview, SAMPLE};

    fn data() -> (TempDir, DataFolder) {
        let home = tempfile::tempdir().unwrap();
        let data = DataFolder::at(home.path()).unwrap();
        (home, data)
    }

    #[test]
    fn a_development_build_makes_the_sample_save_each_time() {
        let (_home, data) = data();
        for _ in 0..2 {
            let preview = Preview::load(&data).unwrap();
            let career = preview.ask(app::career).unwrap().unwrap();
            assert_eq!(career.team.name, "Jacaré Esports");
            assert_eq!(career.today, "2027-02-10");
        }
    }

    #[test]
    fn a_release_and_a_phone_have_no_career() {
        let (_home, data) = data();
        for (is_development, sample) in [(false, SAMPLE), (true, "nowhere")] {
            let preview = Preview::make(is_development, Path::new(sample), &data).unwrap();
            assert_eq!(preview.ask(app::career), Ok(None));
            assert!(!data.saves().exists());
        }
    }

    #[test]
    fn a_broken_sample_stops_the_start() {
        let (_home, data) = data();
        let no_package = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        assert!(Preview::make(true, &no_package, &data).is_err());
    }
}
