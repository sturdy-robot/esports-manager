// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Stands in for a career until New Game exists: the sample world, its team and
//! the day in the approved pictures. A release has none of it.

use std::io;
use std::path::Path;

use app::{Career, Squad, World, WorldSource};
use packages::Folders;

const SAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../crates/packages/tests/sample"
);

const TEAM: &str = "team:jacare";
const TODAY: &str = "2027-02-10";

/// The sample world, or nothing where there is no source code, as on a phone.
pub(crate) struct Preview(Option<World>);

impl Preview {
    /// Reads the sample world in a development build.
    ///
    /// # Errors
    ///
    /// Returns an error if the sample world has a problem.
    pub(crate) fn load() -> io::Result<Self> {
        Self::read(cfg!(debug_assertions), Path::new(SAMPLE))
    }

    fn read(is_development: bool, folder: &Path) -> io::Result<Self> {
        if !is_development || !folder.is_dir() {
            return Ok(Self(None));
        }
        Folders(vec![folder.to_owned()])
            .load()
            .map(|world| Self(Some(world)))
            .map_err(|problems| io::Error::other(format!("{problems:?}")))
    }

    pub(crate) fn career(&self) -> Option<Career> {
        app::career(self.0.as_ref()?, &TEAM.parse().ok()?, TODAY.parse().ok()?)
    }

    pub(crate) fn squad(&self) -> Option<Squad> {
        app::squad(self.0.as_ref()?, &TEAM.parse().ok()?, TODAY.parse().ok()?)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{Preview, SAMPLE};

    #[test]
    fn a_development_build_has_the_sample_career() {
        let career = Preview::load().unwrap().career().unwrap();
        assert_eq!(career.team.name, "Jacaré Esports");
        assert_eq!(career.today, "2027-02-10");
    }

    #[test]
    fn a_release_has_no_career() {
        let preview = Preview::read(false, Path::new(SAMPLE)).unwrap();
        assert_eq!(preview.career(), None);
    }

    #[test]
    fn a_phone_has_no_source_code_to_read() {
        let preview = Preview::read(true, Path::new("nowhere")).unwrap();
        assert_eq!(preview.career(), None);
    }

    #[test]
    fn a_broken_sample_stops_the_start() {
        let no_package = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        assert!(Preview::read(true, &no_package).is_err());
    }
}
