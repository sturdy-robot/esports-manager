// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use domain::{Date, PlayerId, Team, TeamId};
use serde::Serialize;
use specta::Type;

use crate::{GenreContent, Image, Svg};

/// A career that the game keeps, such as in a file. Each method reads only what
/// it returns, so a long career opens as fast as a new one.
pub trait Save {
    /// Where the career is now.
    ///
    /// # Errors
    ///
    /// Returns an error if the save is damaged, as every method here does.
    fn now(&mut self) -> Result<Now, BrokenSave>;

    /// One team and its logo.
    ///
    /// # Errors
    ///
    /// Also returns an error if the save has no such team.
    fn team(&mut self, id: &TeamId) -> Result<(Team, Option<Svg>), BrokenSave>;

    /// The players of one team, and every role.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn players_of(&mut self, team: &TeamId) -> Result<GenreContent, BrokenSave>;

    /// The pictures of the players of one team. Not every player has one.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn pictures_of(&mut self, team: &TeamId) -> Result<BTreeMap<PlayerId, Image>, BrokenSave>;
}

/// Where a career is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Now {
    /// The day it is in the game.
    pub today: Date,
    /// The team that the user coaches.
    pub team: TeamId,
}

/// The save can't be read. Trying again won't help.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct BrokenSave {
    /// What is wrong, in English, for a bug report.
    pub detail: String,
}

#[cfg(test)]
pub(crate) mod fake {
    use std::collections::BTreeMap;

    use domain::{Name, PlayerId, Tag, Team, TeamId};

    use super::{BrokenSave, Now, Save};
    use crate::{GenreContent, Image, Svg};

    /// A save with one team.
    pub(crate) struct OneTeam {
        now: Now,
        team: Team,
        logo: Option<Svg>,
        content: moba::Content,
        /// None, until a test adds some.
        pub(crate) pictures: BTreeMap<PlayerId, Image>,
    }

    impl OneTeam {
        /// The user's team, on the day in the approved pictures.
        pub(crate) fn us(logo: Option<Svg>, content: moba::Content) -> Self {
            Self {
                now: Now {
                    today: "2027-02-10".parse().unwrap(),
                    team: "team:us".parse().unwrap(),
                },
                team: Team {
                    name: Name::new("Us").unwrap(),
                    tag: Tag::new("US").unwrap(),
                    region: "region:brazil".parse().unwrap(),
                },
                logo,
                content,
                pictures: BTreeMap::new(),
            }
        }
    }

    impl Save for OneTeam {
        fn now(&mut self) -> Result<Now, BrokenSave> {
            Ok(self.now.clone())
        }

        fn team(&mut self, id: &TeamId) -> Result<(Team, Option<Svg>), BrokenSave> {
            assert_eq!(*id, self.now.team);
            Ok((self.team.clone(), self.logo.clone()))
        }

        fn players_of(&mut self, team: &TeamId) -> Result<GenreContent, BrokenSave> {
            assert_eq!(*team, self.now.team);
            Ok(GenreContent::Moba(self.content.clone()))
        }

        fn pictures_of(&mut self, team: &TeamId) -> Result<BTreeMap<PlayerId, Image>, BrokenSave> {
            assert_eq!(*team, self.now.team);
            Ok(self.pictures.clone())
        }
    }

    /// A save that is damaged everywhere.
    pub(crate) struct Broken;

    pub(crate) fn broken() -> BrokenSave {
        BrokenSave {
            detail: "no such table".to_owned(),
        }
    }

    impl Save for Broken {
        fn now(&mut self) -> Result<Now, BrokenSave> {
            Err(broken())
        }

        fn team(&mut self, _: &TeamId) -> Result<(Team, Option<Svg>), BrokenSave> {
            Err(broken())
        }

        fn players_of(&mut self, _: &TeamId) -> Result<GenreContent, BrokenSave> {
            Err(broken())
        }

        fn pictures_of(&mut self, _: &TeamId) -> Result<BTreeMap<PlayerId, Image>, BrokenSave> {
            Err(broken())
        }
    }
}
