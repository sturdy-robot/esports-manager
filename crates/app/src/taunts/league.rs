// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a league has ahead or has just had, and what its teams did against each
//! other.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use domain::{
    Date, History, Key, Meeting, Moment, Play, Score, TAUNT_DAYS, Taunt, TeamId, TournamentId,
    days_later, someone_taunts,
};
use rand_chacha::ChaCha8Rng;

use super::played;
use super::rivals::{Duel, choose, duels};
use crate::bracket::decides_title;
use crate::newsroom::at;
use crate::results::DayResult;
use crate::{BrokenSave, DueMatch, FIRST_SEASON, KeptMatch, KeptTournament, MatchId, Save, draw};

/// A league with matches today or in the next days.
pub(super) struct League<'a> {
    id: &'a TournamentId,
    kept: &'a KeptTournament,
    /// The day of every match that is known.
    dates: BTreeSet<Date>,
    occasions: Vec<Occasion>,
}

/// A match that someone can talk about this evening: one of the next days, or one
/// that they have just won.
pub(super) struct Occasion {
    pub(super) due: DueMatch,
    /// Who won it, if it is over.
    pub(super) won: Option<JustWon>,
    is_bracket: bool,
    /// Whether it decides the title.
    pub(super) is_final: bool,
    /// Whether the two teams are next to each other in the table.
    pub(super) is_close: bool,
}

impl Occasion {
    pub(super) fn has_won(&self, team: &TeamId) -> bool {
        self.won.as_ref().is_some_and(|won| won.winner == *team)
    }

    /// What is going on for a team with this history, before anyone chooses whom it
    /// is about.
    pub(super) fn taunt(&self, history: History) -> Taunt {
        Taunt {
            is_about_team: false,
            moment: if self.won.is_some() {
                Moment::AfterWin
            } else {
                Moment::BeforeMatch
            },
            history,
            is_final: self.is_final,
            is_sweep: self.won.as_ref().is_some_and(|won| won.is_sweep),
        }
    }
}

/// How a match of today ended.
pub(super) struct JustWon {
    winner: TeamId,
    /// Whether the winner lost no game, in a match that has more than one.
    is_sweep: bool,
}

/// A match that two teams already played.
pub(super) struct Past {
    pub(super) game: domain::Match,
    pub(super) score: Score,
    is_final: bool,
}

impl<'a> League<'a> {
    /// `results` has those of today's matches that the save doesn't have yet.
    pub(super) fn read(
        save: &mut dyn Save,
        (id, kept): (&'a TournamentId, &'a KeptTournament),
        today: Date,
        results: &[DayResult],
    ) -> Result<Self, BrokenSave> {
        let mut league = Self {
            id,
            kept,
            dates: BTreeSet::new(),
            occasions: Vec::new(),
        };
        let mut due = Vec::new();
        for days in 1..=TAUNT_DAYS {
            due.extend(save.due_on(days_later(today, days))?);
        }
        due.retain(|due| due.id.tournament == *id);
        for (split, _) in kept.tournament.splits.iter() {
            let matches = played::matches(save, (id, split), results)?;
            league.dates.extend(matches.iter().map(|one| one.game.date));
            let over = matches.iter().filter(|one| one.game.date == today);
            let over: Vec<(&KeptMatch, JustWon)> = over
                .filter_map(|one| Some((one, JustWon::new(one)?)))
                .collect();
            let own = due.extract_if(.., |due| due.id.split == *split);
            // Nobody looks ahead to a team that they met today.
            let own = own.filter(|due| {
                let (first, second) = &due.game.teams;
                !over
                    .iter()
                    .any(|(one, _)| is_between(&one.game, first, second))
            });
            let ahead: Vec<(DueMatch, Option<JustWon>)> = own.map(|due| (due, None)).collect();
            let over = over.into_iter();
            let over = over.map(|(one, won)| (league.just_played(split, one), Some(won)));
            let all: Vec<_> = ahead.into_iter().chain(over).collect();
            let all = all.into_iter();
            let all = all.filter_map(|(due, won)| league.occasion((due, won), &matches));
            let all: Vec<Occasion> = all.collect();
            league.occasions.extend(all);
        }
        Ok(league)
    }

    fn just_played(&self, split: &Key, one: &KeptMatch) -> DueMatch {
        DueMatch {
            id: MatchId {
                tournament: self.id.clone(),
                split: split.clone(),
                stage: one.stage.clone(),
                // There is only one season so far.
                season: FIRST_SEASON,
                number: one.number,
            },
            game: one.game.clone(),
        }
    }

    fn occasion(
        &self,
        (due, won): (DueMatch, Option<JustWon>),
        matches: &[KeptMatch],
    ) -> Option<Occasion> {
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
        Some(Occasion {
            won,
            is_bracket,
            is_final: decides_title(stages, &due.id.stage, due.id.number),
            is_close,
            due,
        })
    }

    /// The two players, if someone provokes a rival this evening.
    pub(super) fn someone_talks(
        self,
        save: &mut dyn Save,
        (today, results): (Date, &[DayResult]),
        random: &mut ChaCha8Rng,
    ) -> Result<Option<Duel>, BrokenSave> {
        let is_bracket = self.occasions.iter().any(|one| one.is_bracket);
        if self.occasions.is_empty() || !someone_taunts(&self.dates, today, is_bracket, random) {
            return Ok(None);
        }
        let mut all = Vec::new();
        for occasion in &self.occasions {
            all.extend(duels(save, occasion, results)?);
        }
        choose(save, all, today, random)
    }
}

impl JustWon {
    /// Nobody won a match that isn't over, or that ended in a draw.
    fn new(one: &KeptMatch) -> Option<Self> {
        let (first, second) = one.score?.games();
        let winner = match first.cmp(&second) {
            Ordering::Greater => &one.game.teams.0,
            Ordering::Less => &one.game.teams.1,
            Ordering::Equal => return None,
        };
        Some(Self {
            winner: winner.clone(),
            is_sweep: first.min(second) == 0 && first.max(second) > 1,
        })
    }
}

/// Every match that two teams played against each other, also today. The newest
/// comes first.
pub(super) fn history(
    save: &mut dyn Save,
    (one, other): (&TeamId, &TeamId),
    results: &[DayResult],
) -> Result<Vec<Past>, BrokenSave> {
    let mut all = Vec::new();
    for (id, kept) in save.tournaments()? {
        let teams = kept.tournament.teams.as_slice();
        if ![one, other].into_iter().all(|team| teams.contains(team)) {
            continue;
        }
        for (key, split) in kept.tournament.splits.iter() {
            let is_final = |stage: &Key, number| decides_title(&split.stages, stage, number);
            let matches = played::matches(save, (&id, key), results)?.into_iter();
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
    let past = history(save, (winner, loser), &[])?;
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

pub(super) fn is_between(game: &domain::Match, one: &TeamId, other: &TeamId) -> bool {
    let (first, second) = &game.teams;
    (first, second) == (one, other) || (first, second) == (other, one)
}
