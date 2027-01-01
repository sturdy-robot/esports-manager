// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt::{self, Display, Formatter};

use domain::{Date, Key, Match, Score, TeamId, TournamentId};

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

/// Plays every match of a day that isn't over yet.
///
/// A result depends only on the seed, the match and the line-ups. So a mod that
/// adds another tournament doesn't change it.
pub(crate) fn play_all(
    save: &mut dyn Save,
    day: Date,
) -> Result<Vec<(MatchId, Score)>, BrokenSave> {
    let seed = save.seed()?;
    let mut results = Vec::new();
    for DueMatch { id, game } in save.due_on(day)? {
        let (first, second) = &game.teams;
        let (GenreContent::Moba(first_squad), GenreContent::Moba(second_squad)) =
            (save.players_of(first)?, save.players_of(second)?);
        let line_ups = (
            first_squad.best_line_up(first),
            second_squad.best_line_up(second),
        );
        let mut random = stream(seed, &format!("result:{id}"));
        let score = Score::play(game.best_of, || {
            moba::first_wins(&line_ups.0, &line_ups.1, &mut random)
        });
        results.push((id, score));
    }
    Ok(results)
}

/// Whether the team still has to play on this day.
pub(crate) fn plays_on(save: &mut dyn Save, team: &TeamId, day: Date) -> Result<bool, BrokenSave> {
    let due = save.due_on(day)?;
    Ok(due.iter().any(|DueMatch { game, .. }| {
        let (first, second) = &game.teams;
        [first, second].contains(&team)
    }))
}
