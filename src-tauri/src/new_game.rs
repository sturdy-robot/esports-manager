// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What New Game needs from the computer: the world on the disk, the time and
//! new random numbers.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use app::{NoWorld, PackageId, World, WorldSource};
use db::Stamp;
use packages::Folders;

const SOURCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../content/base");

/// The folder of the world that comes with the game.
pub(crate) struct BaseWorld(PathBuf);

impl BaseWorld {
    /// Finds the folder. It may be missing, and then only New Game doesn't work.
    ///
    /// # Errors
    ///
    /// Returns an error if the system doesn't say where the program is.
    pub(crate) fn find() -> anyhow::Result<Self> {
        let shipped = data_folder::base_world()?;
        Ok(Self(choose(shipped, cfg!(debug_assertions))))
    }

    /// Reads it again each time, so someone who edits it sees every change.
    pub(crate) fn load(&self) -> Result<World, NoWorld> {
        Ok(Folders(vec![self.0.clone()]).load()?)
    }

    /// The packages that the game has now. A world with a problem has none.
    pub(crate) fn installed(&self) -> BTreeSet<PackageId> {
        let packages = self.load().map(|world| world.packages);
        let packages = packages.unwrap_or_default().into_iter();
        packages.map(|package| package.id).collect()
    }

    #[cfg(test)]
    pub(crate) fn at(folder: &str) -> Self {
        Self(Path::new(env!("CARGO_MANIFEST_DIR")).join(folder))
    }
}

/// A development build has no world next to it, so it uses the source.
fn choose(shipped: PathBuf, is_development: bool) -> PathBuf {
    if is_development && !shipped.is_dir() {
        Path::new(SOURCE).to_owned()
    } else {
        shipped
    }
}

/// What makes a new save different from every other one.
#[expect(
    clippy::disallowed_methods,
    reason = "ADR 0005: only game code can't read the clock"
)]
pub(crate) fn stamp() -> io::Result<Stamp> {
    let time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let time = time.map_err(io::Error::other)?;
    let number = || getrandom::u64().map_err(io::Error::from);
    Ok(Stamp {
        career: number()?,
        seed: number()?,
        made: i64::try_from(time.as_millis()).map_err(io::Error::other)?,
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{BaseWorld, SOURCE, choose, stamp};

    #[test]
    fn a_release_only_uses_the_world_next_to_it() {
        let missing = Path::new("nowhere").to_owned();
        assert_eq!(choose(missing.clone(), false), missing);
        assert_eq!(choose(missing, true), Path::new(SOURCE));
        let there = Path::new(env!("CARGO_MANIFEST_DIR")).to_owned();
        assert_eq!(choose(there.clone(), true), there);
    }

    #[test]
    fn the_world_of_the_game_has_no_problems() {
        assert_eq!(BaseWorld::find().unwrap().load().unwrap().teams.len(), 8);
    }

    #[test]
    fn a_folder_without_a_world_says_what_is_wrong() {
        let problem = BaseWorld::at("src").load().unwrap_err();
        assert!(problem.detail.contains("NoManifest"), "{problem:?}");
    }

    #[test]
    fn every_stamp_is_different() {
        let [first, second] = [stamp().unwrap(), stamp().unwrap()];
        assert_ne!(first.career, second.career);
        assert_ne!(first.seed, second.seed);
        assert_ne!(first.career, first.seed);
        let start_of_2026 = 1_767_225_600_000;
        assert!(first.made > start_of_2026 && second.made >= first.made);
    }
}
