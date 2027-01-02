// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a league has ahead, and what its teams did against each other.

use std::collections::BTreeSet;

use domain::{
    Date, History, Key, Meeting, Play, Score, TAUNT_DAYS, TeamId, TournamentId, days_later,
    someone_taunts,
};
use rand_chacha::ChaCha8Rng;

use super::rivals::{Duel, choose, duels};
use crate::bracket::decides_title;
use crate::newsroom::at;
use crate::results::DayResult;
use crate::{BrokenSave, DueMatch, FIRST_SEASON, KeptMatch, KeptTournament, Save, draw};

/// A league with matches in the next days.
pub(super) struct League<'a> {
    kept: &'a KeptTournament,
    /// The day of every match that is known.
    dates: BTreeSet<Date>,
    next: Vec<Next>,
}

/// A match of the next days.
pub(super) struct Next {
    pub(super) due: DueMatch,
    is_bracket: bool,
    /// Whether it decides the title.
    pub(super) is_final: bool,
    /// Whether the two teams are next to each other in the table.
    pub(super) is_close: bool,
}

/// A match that two teams already played.
pub(super) struct Past {
    pub(super) game: domain::Match,
    pub(super) score: Score,
    is_final: bool,
}

impl<'a> League<'a> {
    /// `results` has today's matches. The save doesn't have them yet, so nobody
    /// talks about a team that they met today.
    pub(super) fn read(
        save: &mut dyn Save,
        (id, kept): (&TournamentId, &'a KeptTournament),
        today: Date,
        results: &[DayResult],
    ) -> Result<Self, BrokenSave> {
        let mut league = Self {
            kept,
            dates: BTreeSet::new(),
            next: Vec::new(),
        };
        let mut due = Vec::new();
        for days in 1..=TAUNT_DAYS {
            due.extend(save.due_on(days_later(today, days))?);
        }
        let met = |due: &DueMatch| {
            let (first, second) = &due.game.teams;
            let mut today = results.iter().map(|one| &one.due.game);
            today.any(|game| is_between(game, first, second))
        };
        due.retain(|due| due.id.tournament == *id && !met(due));
        // Most days have none, and then there is nothing else to read.
        if due.is_empty() {
            return Ok(league);
        }
        for (split, _) in kept.tournament.splits.iter() {
            let matches = save.matches(id, split)?;
            league.dates.extend(matches.iter().map(|one| one.game.date));
            let own = due.extract_if(.., |due| due.id.split == *split);
            let own = own.filter_map(|due| league.next(due, &matches));
            let own: Vec<Next> = own.collect();
            league.next.extend(own);
        }
        Ok(league)
    }

    fn next(&self, due: DueMatch, matches: &[KeptMatch]) -> Option<Next> {
        let tournament = &self.kept.tournament;
        let stages = &tournament.splits.get(&due.id.split)?.stages;
        let (is_bracket, is_close) = match &stages.all().get(&due.id.stage)?.play {
            Play::Bracket(_) => (true, false),
            Play::RoundRobin(round_robin) => {
                let own = draw::of_stage(matches, &due.id.stage);
                let table = draw::table(round_robin, tournament.teams.as_slice(), &own);
                let (first, second) = &due.game.teams;
                let places = at(&table, first).zip(at(&table, second));
                (
                    false,
                    places.is_some_and(|(one, other)| one.is_next_to(other)),
                )
            }
        };
        Some(Next {
            is_bracket,
            is_final: decides_title(stages, &due.id.stage, due.id.number),
            is_close,
            due,
        })
    }

    /// The two players, if someone provokes a rival today.
    pub(super) fn someone_talks(
        self,
        save: &mut dyn Save,
        today: Date,
        random: &mut ChaCha8Rng,
    ) -> Result<Option<Duel>, BrokenSave> {
        let is_bracket = self.next.iter().any(|one| one.is_bracket);
        if self.next.is_empty() || !someone_taunts(&self.dates, today, is_bracket, random) {
            return Ok(None);
        }
        let mut all = Vec::new();
        for next in self.next {
            all.extend(duels(save, &next)?);
        }
        choose(save, all, today, random)
    }
}

/// Every match that two teams played against each other, in any season. The
/// newest comes first.
pub(super) fn history(
    save: &mut dyn Save,
    (one, other): (&TeamId, &TeamId),
) -> Result<Vec<Past>, BrokenSave> {
    let mut all = Vec::new();
    let now = save.season()?;
    for (id, kept) in save.tournaments()? {
        for (key, split) in kept.tournament.splits.iter() {
            let is_final = |stage: &Key, number| decides_title(&split.stages, stage, number);
            let mut matches = Vec::new();
            for season in FIRST_SEASON..=now {
                matches.extend(save.season_matches(&id, key, season)?);
            }
            let matches = matches.into_iter();
            all.extend(matches.filter_map(|kept| {
                let score = kept.score?;
                is_between(&kept.game, one, other).then(|| Past {
                    is_final: is_final(&kept.stage, kept.number),
                    score,
                    game: kept.game,
                })
            }));
        }
    }
    all.sort_by_key(|past| past.game.date);
    all.reverse();
    Ok(all)
}

/// How many of their last finals in a row a team has won against another one.
pub(crate) fn finals_won(
    save: &mut dyn Save,
    (winner, loser): (&TeamId, &TeamId),
) -> Result<usize, BrokenSave> {
    let past = history(save, (winner, loser))?;
    let meetings: Vec<Meeting> = past.iter().map(|past| past.seen_by(winner)).collect();
    Ok(History::new(&meetings).finals)
}

impl Past {
    pub(super) fn seen_by(&self, team: &TeamId) -> Meeting {
        let (first, second) = self.score.games();
        Meeting {
            has_won: first.cmp(&second).is_gt() == (self.game.teams.0 == *team),
            is_final: self.is_final,
        }
    }
}

fn is_between(game: &domain::Match, one: &TeamId, other: &TeamId) -> bool {
    let (first, second) = &game.teams;
    (first, second) == (one, other) || (first, second) == (other, one)
}
