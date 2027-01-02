// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

#[cfg(test)]
pub(crate) mod fake;

use std::collections::{BTreeMap, BTreeSet};

use domain::{
    Date, Effect, Key, Match, Morale, Personality, PlayerId, Region, Score, Seasons, Team, TeamId,
    Tournament, TournamentId, Trust,
};
use serde::Serialize;
use specta::Type;

use crate::{
    DueMatch, GameRecords, GenreContent, Image, KeptTalk, KeptTaunt, MatchId, NewsChoices, Svg,
};

/// A career that the game keeps, such as in a file. Each method reads only what
/// it returns, so a long career opens as fast as a new one.
pub trait Save {
    /// Where the career is now.
    ///
    /// # Errors
    ///
    /// Returns an error if the save is damaged, as every method here does.
    fn now(&mut self) -> Result<Now, BrokenSave>;

    /// When each season of the career begins.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn seasons(&mut self) -> Result<Seasons, BrokenSave>;

    /// The season it is now. The first one is 1.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn season(&mut self) -> Result<u16, BrokenSave> {
        let today = self.now()?.today;
        Ok(self.seasons()?.on(today))
    }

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

    /// The trust in the coach of every player whose trust isn't
    /// [`Trust::START`].
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn trust(&mut self) -> Result<BTreeMap<PlayerId, Trust>, BrokenSave>;

    /// What a player is like in this career.
    ///
    /// # Errors
    ///
    /// Also returns an error if the save has no such player.
    fn personality(&mut self, player: &PlayerId) -> Result<Personality, BrokenSave>;

    /// Every talk that a player asked for. The first one comes first, and a
    /// talk's number is its place.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn talks(&mut self) -> Result<Vec<KeptTalk>, BrokenSave>;

    /// The last matches that a team played, at most this many. The newest comes
    /// first.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn last_results(&mut self, team: &TeamId, most: u8) -> Result<Vec<(Match, Score)>, BrokenSave>;

    /// What happened in each game of a match, in order. It is empty before the
    /// match is played.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn games(&mut self, id: &MatchId) -> Result<GameRecords, BrokenSave>;

    /// What happened in every match of a tournament that was played in this
    /// season.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn season_games(
        &mut self,
        tournament: &TournamentId,
        season: u16,
    ) -> Result<Vec<GameRecords>, BrokenSave>;

    /// Every tournament, with the teams and the days of this season.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn tournaments(&mut self) -> Result<BTreeMap<TournamentId, KeptTournament>, BrokenSave>;

    /// One tournament, with the teams and the days of this season, or nothing if
    /// the save doesn't have it.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn tournament(&mut self, id: &TournamentId) -> Result<Option<KeptTournament>, BrokenSave>;

    /// The matches of a split in one season whose teams are known. They are in the
    /// order of the stages, and then of each stage's own.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn season_matches(
        &mut self,
        tournament: &TournamentId,
        split: &Key,
        season: u16,
    ) -> Result<Vec<KeptMatch>, BrokenSave>;

    /// The same for this season.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn matches(
        &mut self,
        tournament: &TournamentId,
        split: &Key,
    ) -> Result<Vec<KeptMatch>, BrokenSave> {
        let season = self.season()?;
        self.season_matches(tournament, split, season)
    }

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

    /// Every provocation since this day, and what the coach did about it. The first
    /// one comes first.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn taunts(&mut self, since: Date) -> Result<Vec<KeptTaunt>, BrokenSave>;

    /// The stories and scenes of the career, and when the news used each one.
    ///
    /// # Errors
    ///
    /// See [`Save::now`].
    fn news_choices(&mut self) -> Result<NewsChoices, BrokenSave>;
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
    /// Its place in the order of the stage. The first one is 1.
    pub number: u16,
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
