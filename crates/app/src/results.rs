// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::cmp::Ordering;
use std::fmt::{self, Display, Formatter};

use domain::{Chance, Date, Key, Match, PlayerId, Score, TeamId, TournamentId};

use moba::{GameRecord, LineUp, Series, Strength};

use crate::feelings::Feelings;
use crate::random::stream;
use crate::{BrokenSave, GenreContent, Save};

/// Names a match of a career for good.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchId {
    /// The tournament.
    pub tournament: TournamentId,
    /// The split.
    pub split: Key,
    /// The stage.
    pub stage: Key,
    /// The season of the career. The first one is 1.
    pub season: u16,
    /// Its place in the order of the stage. The first one is 1.
    pub number: u16,
}

impl Display for MatchId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let Self {
            tournament,
            split,
            stage,
            season,
            number,
        } = self;
        write!(formatter, "{tournament}/{split}/{stage}/{season}/{number}")
    }
}

/// A match that nobody has played yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueMatch {
    /// Which one it is.
    pub id: MatchId,
    /// Who plays, and when.
    pub game: Match,
}

/// What happened in each game of a match, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameRecords {
    /// The games of a MOBA.
    Moba(Vec<GameRecord>),
}

/// How a match ended, and how its games went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayedMatch {
    /// Which one it is.
    pub id: MatchId,
    /// The games of each team.
    pub score: Score,
    /// What happened in each game, in order.
    pub games: GameRecords,
}

/// A match that was played today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DayResult {
    /// The match.
    pub(crate) due: DueMatch,
    /// How it ended.
    pub(crate) score: Score,
    /// The chance that the first team had.
    pub(crate) chance: Chance,
    /// What happened in each game, in order.
    pub(crate) games: GameRecords,
}

impl From<DayResult> for PlayedMatch {
    fn from(result: DayResult) -> Self {
        let DayResult {
            due, score, games, ..
        } = result;
        Self {
            id: due.id,
            score,
            games,
        }
    }
}

/// Plays every match of a day that isn't over yet.
///
/// A result depends only on the seed, the match, the line-ups and the morale with
/// which the day began. So the order of a day's matches doesn't matter.
pub(crate) fn play_all(
    save: &mut dyn Save,
    day: Date,
    feelings: &mut Feelings,
) -> Result<Vec<DayResult>, BrokenSave> {
    let seed = save.seed()?;
    let mut results = Vec::new();
    for due in save.due_on(day)? {
        let DueMatch { id, game } = &due;
        let (first, second) = &game.teams;
        let (GenreContent::Moba(first_squad), GenreContent::Moba(second_squad)) =
            (save.players_of(first)?, save.players_of(second)?);
        let (first, second) = (
            first_squad.best_line_up(first),
            second_squad.best_line_up(second),
        );
        let chance = strength(&first, feelings).chance_against(strength(&second, feelings));
        let mut random = stream(seed, &format!("result:{id}"));
        let mut first_wins = Vec::new();
        let score = Score::play(game.best_of, || {
            let has_won = chance.happens(&mut random);
            first_wins.push(has_won);
            has_won
        });
        // Another stream, so how a game went never changes who won the next one.
        let series = Series {
            teams: (&first, &second),
            best_of: game.best_of,
            chance,
            first_wins: &first_wins,
        };
        let morale = |player: &PlayerId| feelings.this_morning(player);
        let mut random = stream(seed, &format!("record:{id}"));
        let games = GameRecords::Moba(series.records(morale, &mut random));
        // Another stream, so how the players feel never changes the games.
        let mut moods = stream(seed, &format!("morale:{id}"));
        let (won, lost) = score.games();
        match won.cmp(&lost) {
            Ordering::Greater => feelings.after_match(&first, &second, chance, &mut moods),
            Ordering::Less => feelings.after_match(&second, &first, chance.against(), &mut moods),
            // A draw changes nothing.
            Ordering::Equal => {}
        }
        results.push(DayResult {
            due,
            score,
            chance,
            games,
        });
    }
    Ok(results)
}

fn strength(line_up: &LineUp<'_>, feelings: &Feelings) -> Strength {
    Strength::new(line_up, |player| feelings.this_morning(player))
}

/// Whether the team still has to play on this day.
pub(crate) fn plays_on(save: &mut dyn Save, team: &TeamId, day: Date) -> Result<bool, BrokenSave> {
    let due = save.due_on(day)?;
    Ok(due.iter().any(|DueMatch { game, .. }| {
        let (first, second) = &game.teams;
        [first, second].contains(&team)
    }))
}
