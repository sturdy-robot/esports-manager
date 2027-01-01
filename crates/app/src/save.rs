// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};

use domain::{
    Date, Effect, Key, Match, Morale, PlayerId, Region, Score, Team, TeamId, Tournament,
    TournamentId,
};
use serde::Serialize;
use specta::Type;

use crate::{DueMatch, GenreContent, Image, Svg};

/// A career that the game keeps, such as in a file. Each method reads only what
/// it returns, so a long career opens as fast as a new one.
pub trait Save {
    /// Where the career is now.
    ///
    /// # Errors
    ///
    /// Returns an error if the save is damaged, as every method here does.
    fn now(&mut self) -> Result<Now, BrokenSave>;

    /// What decides everything random in the career.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn seed(&mut self) -> Result<u64, BrokenSave>;

    /// What the background of the user's coach changes.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn effects(&mut self) -> Result<BTreeSet<Effect>, BrokenSave>;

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

    /// The morale of every player whose morale isn't [`Morale::OKAY`].
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn morale(&mut self) -> Result<BTreeMap<PlayerId, Morale>, BrokenSave>;

    /// Every tournament.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn tournaments(&mut self) -> Result<BTreeMap<TournamentId, KeptTournament>, BrokenSave>;

    /// One tournament, or nothing if the save doesn't have it.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn tournament(&mut self, id: &TournamentId) -> Result<Option<KeptTournament>, BrokenSave>;

    /// The matches of a split in this season whose teams are known. They are in
    /// the order of the stages, and then of each stage's own.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn matches(
        &mut self,
        tournament: &TournamentId,
        split: &Key,
    ) -> Result<Vec<KeptMatch>, BrokenSave>;

    /// The matches of one day, in every tournament, that nobody has played yet.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn due_on(&mut self, day: Date) -> Result<Vec<DueMatch>, BrokenSave>;

    /// The day of the first match that a team hasn't played yet, if it has one.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn next_match_day(&mut self, team: &TeamId) -> Result<Option<Date>, BrokenSave>;
}

/// A tournament with what its pages show around it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptTournament {
    /// The tournament.
    pub tournament: Tournament,
    /// Where it is played, if it belongs to one region.
    pub region: Option<Region>,
    /// Its logo. Not every tournament has one.
    pub logo: Option<Svg>,
}

/// A match of a stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptMatch {
    /// The stage.
    pub stage: Key,
    /// Who plays, and when.
    pub game: Match,
    /// How it ended, if it is over.
    pub score: Option<Score>,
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
    use std::collections::{BTreeMap, BTreeSet};

    use domain::{Date, Effect, Key, Morale, Name, PlayerId, Tag, Team, TeamId, TournamentId};

    use super::{BrokenSave, KeptMatch, KeptTournament, Now, Save};
    use crate::{DueMatch, GenreContent, Image, Svg};

    /// A save with one team.
    pub(crate) struct OneTeam {
        pub(crate) now: Now,
        pub(crate) seed: u64,
        /// None, until a test adds some.
        pub(crate) effects: BTreeSet<Effect>,
        team: Team,
        logo: Option<Svg>,
        content: moba::Content,
        /// None, until a test adds some.
        pub(crate) pictures: BTreeMap<PlayerId, Image>,
        /// The pictures of every other team.
        pub(crate) rival_pictures: BTreeMap<PlayerId, Image>,
        /// The teams that it plays against. None, until a test adds some.
        pub(crate) rivals: BTreeMap<TeamId, Team>,
        /// Everyone is okay, until a test changes it.
        pub(crate) morale: BTreeMap<PlayerId, Morale>,
        pub(crate) tournaments: BTreeMap<TournamentId, KeptTournament>,
        /// The matches of every split.
        pub(crate) matches: Vec<KeptMatch>,
        /// What nobody has played yet. None, until a test adds some.
        pub(crate) due: Vec<DueMatch>,
    }

    impl OneTeam {
        pub(crate) fn on(self, today: &str) -> Self {
            let today = today.parse().unwrap();
            let now = Now { today, ..self.now };
            Self { now, ..self }
        }

        pub(crate) fn with(self, content: moba::Content) -> Self {
            Self { content, ..self }
        }

        /// The user's team, on the day in the approved pictures.
        pub(crate) fn us(logo: Option<Svg>, content: moba::Content) -> Self {
            Self {
                now: Now {
                    today: "2027-02-10".parse().unwrap(),
                    team: "team:us".parse().unwrap(),
                },
                seed: 7,
                effects: BTreeSet::new(),
                team: Team {
                    name: Name::new("Us").unwrap(),
                    tag: Tag::new("US").unwrap(),
                    region: "region:brazil".parse().unwrap(),
                },
                logo,
                content,
                pictures: BTreeMap::new(),
                rival_pictures: BTreeMap::new(),
                rivals: BTreeMap::new(),
                morale: BTreeMap::new(),
                tournaments: BTreeMap::new(),
                matches: Vec::new(),
                due: Vec::new(),
            }
        }
    }

    impl Save for OneTeam {
        fn now(&mut self) -> Result<Now, BrokenSave> {
            Ok(self.now.clone())
        }

        fn seed(&mut self) -> Result<u64, BrokenSave> {
            Ok(self.seed)
        }

        fn effects(&mut self) -> Result<BTreeSet<Effect>, BrokenSave> {
            Ok(self.effects.clone())
        }

        fn team(&mut self, id: &TeamId) -> Result<(Team, Option<Svg>), BrokenSave> {
            if let Some(rival) = self.rivals.get(id) {
                return Ok((rival.clone(), None));
            }
            assert_eq!(*id, self.now.team);
            Ok((self.team.clone(), self.logo.clone()))
        }

        fn players_of(&mut self, team: &TeamId) -> Result<GenreContent, BrokenSave> {
            assert!(*team == self.now.team || self.rivals.contains_key(team));
            Ok(GenreContent::Moba(self.content.clone()))
        }

        fn pictures_of(&mut self, team: &TeamId) -> Result<BTreeMap<PlayerId, Image>, BrokenSave> {
            let is_ours = *team == self.now.team;
            let pictures = if is_ours {
                &self.pictures
            } else {
                &self.rival_pictures
            };
            Ok(pictures.clone())
        }

        fn morale(&mut self) -> Result<BTreeMap<PlayerId, Morale>, BrokenSave> {
            Ok(self.morale.clone())
        }

        fn tournaments(&mut self) -> Result<BTreeMap<TournamentId, KeptTournament>, BrokenSave> {
            Ok(self.tournaments.clone())
        }

        fn tournament(&mut self, id: &TournamentId) -> Result<Option<KeptTournament>, BrokenSave> {
            Ok(self.tournaments.get(id).cloned())
        }

        fn matches(&mut self, _: &TournamentId, _: &Key) -> Result<Vec<KeptMatch>, BrokenSave> {
            Ok(self.matches.clone())
        }

        fn due_on(&mut self, day: Date) -> Result<Vec<DueMatch>, BrokenSave> {
            let due = self.due.iter().filter(|due| due.game.date == day);
            Ok(due.cloned().collect())
        }

        fn next_match_day(&mut self, team: &TeamId) -> Result<Option<Date>, BrokenSave> {
            let games = self.due.iter().map(|due| &due.game);
            let own = games.filter(|game| [&game.teams.0, &game.teams.1].contains(&team));
            Ok(own.map(|game| game.date).min())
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

        fn seed(&mut self) -> Result<u64, BrokenSave> {
            Err(broken())
        }

        fn effects(&mut self) -> Result<BTreeSet<Effect>, BrokenSave> {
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

        fn morale(&mut self) -> Result<BTreeMap<PlayerId, Morale>, BrokenSave> {
            Err(broken())
        }

        fn tournaments(&mut self) -> Result<BTreeMap<TournamentId, KeptTournament>, BrokenSave> {
            Err(broken())
        }

        fn tournament(&mut self, _: &TournamentId) -> Result<Option<KeptTournament>, BrokenSave> {
            Err(broken())
        }

        fn matches(&mut self, _: &TournamentId, _: &Key) -> Result<Vec<KeptMatch>, BrokenSave> {
            Err(broken())
        }

        fn due_on(&mut self, _: Date) -> Result<Vec<DueMatch>, BrokenSave> {
            Err(broken())
        }

        fn next_match_day(&mut self, _: &TeamId) -> Result<Option<Date>, BrokenSave> {
            Err(broken())
        }
    }
}
