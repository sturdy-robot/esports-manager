// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Stands in for a career until New Game exists: the sample world, its team and
//! the day in the approved pictures. A release has none of it.

use std::io;
use std::path::Path;

use app::{Squad, World, WorldSource};
use packages::Folders;

const SAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../crates/packages/tests/sample"
);

/// The sample world, or nothing where there is no source code, as on a phone.
pub(crate) struct Preview(Option<World>);

impl Preview {
    /// # Errors
    ///
    /// Returns an error if the sample world has a problem.
    pub(crate) fn load() -> io::Result<Self> {
        let folder = Path::new(SAMPLE);
        if !cfg!(debug_assertions) || !folder.is_dir() {
            return Ok(Self(None));
        }
        Folders(vec![folder.to_owned()])
            .load()
            .map(|world| Self(Some(world)))
            .map_err(|problems| io::Error::other(format!("{problems:?}")))
    }

    pub(crate) fn squad(&self) -> Option<Squad> {
        let team = "team:jacare".parse().ok()?;
        let today = "2027-02-10".parse().ok()?;
        app::squad(self.0.as_ref()?, &team, today)
    }
}

#[cfg(test)]
mod tests {
    use super::Preview;

    #[test]
    fn the_preview_has_a_squad() {
        let squad = Preview::load().unwrap().squad().unwrap();
        assert_eq!(squad.team.name, "Jacaré Esports");
    }

    #[test]
    fn without_a_world_there_is_no_squad() {
        assert_eq!(Preview(None).squad(), None);
    }
}
