// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the table, the calendar and the bracket say about a match.

use std::collections::BTreeMap;

use domain::{AfterLoss, AfterWin, Gap, Match, Play, Stakes, Standing, TablePlace, TeamId};

use super::scoop::number;
use super::{Value, Won};
use crate::bracket::{self, BracketOutcome, BracketView};
use crate::results::DayResult;
use crate::{BrokenSave, DueMatch, KeptMatch, KeptTournament, MatchId, Save, draw};

/// The stage of a match, before the day and after all of today's matches.
pub(super) struct StageToday {
    kept: KeptTournament,
    won: MatchId,
    /// Its table before and after the day. A bracket has none.
    tables: Option<(Vec<Standing>, Vec<Standing>)>,
    /// What the split still has after today, in order.
    later: Vec<Match>,
}

impl StageToday {
    pub(super) fn read(
        save: &mut dyn Save,
        won: &Won<'_>,
        earlier: &[DayResult],
        (today, new): (&[DayResult], &[DueMatch]),
    ) -> Result<Option<Self>, BrokenSave> {
        let id = &won.due.id;
        let Some(kept) = save.tournament(&id.tournament)? else {
            return Ok(None);
        };
        let mut before = save.matches(&id.tournament, &id.split)?;
        let after = with_results(&before, id, today);
        let mut known = before.iter().map(|one| (&one.stage, one.number));
        // The day's other matches are at the same time, except before a deciding game.
        if !known.any(|one| one == (&id.stage, id.number)) {
            before = with_results(&before, id, earlier);
        }
        let split = kept.tournament.splits.get(&id.split);
        let stage = split.and_then(|split| split.stages.all().get(&id.stage));
        let tables = stage.and_then(|stage| match &stage.play {
            Play::RoundRobin(round_robin) => {
                let table = |matches: &[KeptMatch]| {
                    let own = draw::of_stage(matches, &id.stage);
                    draw::table(round_robin, kept.tournament.teams.as_slice(), &own)
                };
                Some((table(&before), table(&after)))
            }
            Play::Bracket(_) => None,
        });
        let is_here = |one: &&DueMatch| {
            let other = &one.id;
            let is_today = today.iter().any(|played| played.due.id == *other);
            (&other.tournament, &other.split) == (&id.tournament, &id.split) && !is_today
        };
        let new = new.iter().filter(is_here).map(|one| &one.game);
        let known = after.iter().filter(|one| one.score.is_none());
        let known = known.map(|one| &one.game);
        let mut later: Vec<Match> = known.chain(new).cloned().collect();
        later.sort_by_key(|game| game.date);
        Ok(Some(Self {
            won: id.clone(),
            kept,
            tables,
            later,
        }))
    }

    pub(super) fn places(&self, team: &TeamId) -> (Option<TablePlace>, Option<TablePlace>) {
        let tables = self.tables.as_ref();
        tables.map_or((None, None), |(before, now)| {
            (at(before, team), at(now, team))
        })
    }

    /// Writes down what the table and the calendar say about a team.
    pub(super) fn tell(
        &self,
        party: &str,
        team: &TeamId,
        values: &mut BTreeMap<&'static str, Value>,
    ) {
        let gap = |what: &str| {
            let name = format!("{party}_{what}");
            let mut all = Gap::OF_MATCH.iter().map(|gap| gap.as_str());
            all.find(|gap| *gap == name)
        };
        let table = self.tables.as_ref().map(|(_, now)| now);
        let line = table.and_then(|table| table.iter().find(|line| line.team == *team));
        if let (Some(name), Some(place)) = (gap("place"), self.places(team).1) {
            values.insert(name, Value::Place(number(place.place)));
        }
        if let (Some(name), Some(line)) = (gap("record"), line) {
            let won = line.won.iter().filter(|has_won| **has_won).count();
            let lost = line.won.len() - won;
            values.insert(name, Value::Text(format!("{won}\u{2013}{lost}")));
        }
        if let (Some(name), Some(next)) = (gap("next"), self.next_of(team)) {
            values.insert(name, Value::Team(next.clone()));
        }
    }

    /// Who a team plays next, if anyone knows.
    fn next_of(&self, team: &TeamId) -> Option<&TeamId> {
        self.later.iter().find_map(|game| {
            let (first, second) = &game.teams;
            if first == team {
                Some(second)
            } else {
                (second == team).then_some(first)
            }
        })
    }

    /// What the match decided, if it is in a bracket.
    pub(super) fn stakes(&self, winner: &TeamId) -> Stakes {
        let matches = self.bracket().map_or_else(Vec::new, |view| view.matches);
        let one = usize::from(self.won.number).checked_sub(1);
        let Some(one) = one.and_then(|place| matches.get(place)) else {
            return Stakes::default();
        };
        let is_last = |of: u32| {
            let next = matches.get(usize::try_from(of).unwrap_or(usize::MAX));
            next.is_some_and(|next| next.loser == BracketOutcome::Out)
        };
        Stakes {
            winner: match &one.winner {
                BracketOutcome::Champion => AfterWin::Title,
                BracketOutcome::GoesOn { .. } => AfterWin::LaterStage,
                BracketOutcome::PlaysOn { .. } => AfterWin::NextMatch {
                    is_known: self.next_of(winner).is_some(),
                },
                BracketOutcome::Out => AfterWin::Nothing,
            },
            loser: match one.loser {
                BracketOutcome::Out => AfterLoss::Out,
                BracketOutcome::PlaysOn { of } if is_last(of) => AfterLoss::LastChance,
                BracketOutcome::PlaysOn { .. }
                | BracketOutcome::GoesOn { .. }
                | BracketOutcome::Champion => AfterLoss::Nothing,
            },
        }
    }

    /// The bracket of the match, if it is in one.
    fn bracket(&self) -> Option<BracketView> {
        let split = self.kept.tournament.splits.get(&self.won.split)?;
        let stage = split.stages.all().get(&self.won.stage)?;
        let Play::Bracket(bracket) = &stage.play else {
            return None;
        };
        let stage = bracket::Stage {
            bracket,
            stages: &split.stages,
            key: &self.won.stage,
            teams: None,
            matches: &[],
        };
        Some(stage.view())
    }
}

/// The matches of a split with all of today's results in them.
fn with_results(before: &[KeptMatch], id: &MatchId, today: &[DayResult]) -> Vec<KeptMatch> {
    let mut all = before.to_vec();
    for DayResult { due, score, .. } in today {
        let other = &due.id;
        if (&other.tournament, &other.split) != (&id.tournament, &id.split) {
            continue;
        }
        // The save doesn't have the deciding games of today.
        all.retain(|one| (&one.stage, one.number) != (&other.stage, other.number));
        all.push(KeptMatch {
            stage: other.stage.clone(),
            number: other.number,
            game: due.game.clone(),
            score: Some(*score),
        });
    }
    all.sort_by_key(|one| one.number);
    all
}

pub(crate) fn at(table: &[Standing], team: &TeamId) -> Option<TablePlace> {
    let place = table.iter().position(|line| line.team == *team)?;
    Some(TablePlace {
        place: place + 1,
        of: table.len(),
        played: table.get(place)?.won.len(),
    })
}
