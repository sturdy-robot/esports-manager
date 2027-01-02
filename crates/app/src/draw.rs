// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which matches come next, and when everyone knows them.

use std::collections::BTreeMap;

use domain::{
    BestOf, Bracket, BracketState, Date, Decision, Key, Match, Play, Played, RoundRobin, Split,
    Stages, Standing, TeamId, Tournament, TournamentId, decide, decided_standings,
};
use rand::seq::SliceRandom;

use crate::random::stream;
use crate::results::DayResult;
use crate::{BrokenSave, DueMatch, KeptMatch, KeptTournament, MatchId, Save, World};

/// The first season of a career. The next one is 2.
pub const FIRST_SEASON: u16 = 1;

/// The matches that everyone knows when a career begins.
///
/// The draw of a stage depends only on the seed, its name, the season and its
/// teams. A mod that adds another tournament doesn't change it.
#[must_use]
pub fn first_draws(world: &World, seed: u64) -> Vec<DueMatch> {
    let tournaments = world.tournaments.iter();
    tournaments
        .flat_map(|(id, tournament)| {
            let year = Year {
                id,
                tournament,
                seed,
            };
            year.new_matches(&BTreeMap::new())
        })
        .collect()
}

/// The matches of a tournament in this season, by split.
type Matches = BTreeMap<Key, Vec<KeptMatch>>;

/// The tournaments that had a match today.
pub(crate) struct Calendar {
    seed: u64,
    open: BTreeMap<TournamentId, (Tournament, Matches)>,
}

impl Calendar {
    pub(crate) fn open(save: &mut dyn Save) -> Result<Self, BrokenSave> {
        Ok(Self {
            seed: save.seed()?,
            open: BTreeMap::new(),
        })
    }

    /// Reads the season of a tournament, if the save has it. A match without its
    /// tournament leads nowhere.
    fn read(&mut self, save: &mut dyn Save, id: &TournamentId) -> Result<(), BrokenSave> {
        if self.open.contains_key(id) {
            return Ok(());
        }
        let Some(KeptTournament { tournament, .. }) = save.tournament(id)? else {
            return Ok(());
        };
        let mut matches = Matches::new();
        for (split, _) in tournament.splits.iter() {
            matches.insert(split.clone(), save.matches(id, split)?);
        }
        self.open.insert(id.clone(), (tournament, matches));
        Ok(())
    }

    /// Writes down a result of today, which the save doesn't have yet.
    fn note(&mut self, DayResult { due, score, .. }: &DayResult) {
        let id = &due.id;
        let season = self.open.get_mut(&id.tournament);
        let split = season.and_then(|(_, matches)| matches.get_mut(&id.split));
        let mut matches = split.into_iter().flatten();
        let one = matches.find(|one| one.stage == id.stage && one.number == id.number);
        if let Some(one) = one {
            one.score = Some(*score);
        }
    }

    /// The matches that these results make known. None of them was known before.
    pub(crate) fn after(
        &mut self,
        save: &mut dyn Save,
        results: &[DayResult],
    ) -> Result<Vec<DueMatch>, BrokenSave> {
        for one in results {
            self.read(save, &one.due.id.tournament)?;
            self.note(one);
        }
        let mut all = Vec::new();
        for (id, (tournament, matches)) in &mut self.open {
            let year = Year {
                id,
                tournament,
                seed: self.seed,
            };
            for due in year.new_matches(matches) {
                let split = matches.entry(due.id.split.clone()).or_default();
                split.push(KeptMatch {
                    stage: due.id.stage.clone(),
                    number: due.id.number,
                    game: due.game.clone(),
                    score: None,
                });
                all.push(due);
            }
        }
        Ok(all)
    }
}

/// One season of a tournament.
struct Year<'a> {
    id: &'a TournamentId,
    tournament: &'a Tournament,
    seed: u64,
}

impl Year<'_> {
    /// The matches that everyone knows by now and `kept` doesn't have.
    ///
    /// Nobody knows the calendar of a split until the one before it ends, and a
    /// stage waits for its teams.
    fn new_matches(&self, kept: &Matches) -> Vec<DueMatch> {
        let mut all = Vec::new();
        for (key, split) in self.tournament.splits.iter() {
            let kept = kept.get(key).map_or(&[][..], Vec::as_slice);
            let (new, is_over) = self.split(key, split, kept);
            all.extend(new);
            if !is_over {
                break;
            }
        }
        all
    }

    /// The new matches of a split, and whether it is over.
    fn split(&self, key: &Key, split: &Split, kept: &[KeptMatch]) -> (Vec<DueMatch>, bool) {
        let everyone = self.tournament.teams.as_slice();
        let places = final_places(&split.stages, everyone, kept);
        let mut all = Vec::new();
        for (stage_key, stage) in split.stages.all().iter() {
            if places.contains_key(stage_key) {
                continue;
            }
            let Some(teams) = split.stages.entrants(stage_key, everyone, &places) else {
                continue;
            };
            let own = of_stage(kept, stage_key);
            let name = format!("{}/{key}/{stage_key}/{FIRST_SEASON}", self.id);
            let next = match &stage.play {
                Play::RoundRobin(round_robin) => self.round_robin(round_robin, teams, &own, &name),
                Play::Bracket(bracket) => next_in_bracket(bracket, &teams, &own),
            };
            all.extend(next.into_iter().map(|(number, game)| {
                let id = MatchId {
                    tournament: self.id.clone(),
                    split: key.clone(),
                    stage: stage_key.clone(),
                    season: FIRST_SEASON,
                    number,
                };
                DueMatch { id, game }
            }));
        }
        (all, places.len() == split.stages.all().iter().count())
    }

    /// The draw of a round robin, or its next deciding game.
    fn round_robin(
        &self,
        round_robin: &RoundRobin,
        mut teams: Vec<TeamId>,
        own: &[&KeptMatch],
        name: &str,
    ) -> Vec<(u16, Match)> {
        let Some(last) = own.last() else {
            let mut random = stream(self.seed, &format!("draw:{name}"));
            return (1..).zip(round_robin.draw(&teams, &mut random)).collect();
        };
        // Otherwise the first team of the list would have it easier in every tie.
        teams.shuffle(&mut stream(self.seed, &format!("deciding:{name}")));
        let Some(Decision::Game(first, second)) = decision(round_robin, &teams, own) else {
            return Vec::new();
        };
        let game = Match {
            date: last.game.date,
            best_of: BestOf::ONE,
            teams: (first, second),
        };
        vec![(last.number + 1, game)]
    }
}

/// The matches of a stage, in order.
pub(crate) fn of_stage<'a>(kept: &'a [KeptMatch], stage: &Key) -> Vec<&'a KeptMatch> {
    kept.iter().filter(|one| one.stage == *stage).collect()
}

/// The final places of each stage that is over.
pub(crate) fn final_places(
    stages: &Stages,
    everyone: &[TeamId],
    kept: &[KeptMatch],
) -> BTreeMap<Key, Vec<TeamId>> {
    let mut places = BTreeMap::new();
    for (key, stage) in stages.all().iter() {
        let Some(teams) = stages.entrants(key, everyone, &places) else {
            continue;
        };
        let own = of_stage(kept, key);
        let over = match &stage.play {
            Play::RoundRobin(round_robin) => match decision(round_robin, &teams, &own) {
                Some(Decision::Places(places)) => Some(places),
                Some(Decision::Game(..)) | None => None,
            },
            Play::Bracket(bracket) => {
                BracketState::new(bracket, &teams, &results(bracket, &own)).places()
            }
        };
        if let Some(over) = over {
            places.insert(key.clone(), over);
        }
    }
    places
}

/// What a round robin needs, or nothing while a match of it isn't over.
fn decision(round_robin: &RoundRobin, teams: &[TeamId], own: &[&KeptMatch]) -> Option<Decision> {
    let (regular, deciding) = parts(round_robin, teams, own);
    let is_whole = regular.len() == round_robin.match_count(teams.len());
    let (regular, deciding) = (played(regular)?, played(deciding)?);
    is_whole.then(|| decide(teams, &regular, &deciding))
}

/// The matches whose teams are known and that the save doesn't have, by their
/// numbers.
fn next_in_bracket(bracket: &Bracket, teams: &[TeamId], own: &[&KeptMatch]) -> Vec<(u16, Match)> {
    let results = results(bracket, own);
    let state = BracketState::new(bracket, teams, &results);
    let known = (1..).zip(state.matches());
    let new = known.filter(|(number, _)| !own.iter().any(|one| one.number == *number));
    new.filter_map(|(number, game)| Some((number, game?)))
        .collect()
}

/// The winner and the loser of each match of a bracket that is over.
pub(crate) fn results(bracket: &Bracket, own: &[&KeptMatch]) -> BTreeMap<Key, (TeamId, TeamId)> {
    let numbered = (1..).zip(bracket.matches.iter());
    let result = |(number, (key, _)): (u16, (&Key, _))| {
        let one = own.iter().find(|one| one.number == number)?;
        let (first, second) = one.game.teams.clone();
        let (won, lost) = one.score?.games();
        let in_order = if won.cmp(&lost).is_gt() {
            (first, second)
        } else {
            (second, first)
        };
        Some((key.clone(), in_order))
    };
    numbered.filter_map(result).collect()
}

/// The table of a round robin. `own` are its matches, in order.
pub(crate) fn table(
    round_robin: &RoundRobin,
    teams: &[TeamId],
    own: &[&KeptMatch],
) -> Vec<Standing> {
    let (regular, deciding) = parts(round_robin, teams, own);
    let over = |matches: &[&KeptMatch]| {
        matches
            .iter()
            .copied()
            .filter_map(result)
            .collect::<Vec<_>>()
    };
    decided_standings(teams, &over(regular), &over(deciding))
}

/// The matches that everyone plays, and then the deciding games.
fn parts<'a, 'b>(
    round_robin: &RoundRobin,
    teams: &[TeamId],
    own: &'a [&'b KeptMatch],
) -> (&'a [&'b KeptMatch], &'a [&'b KeptMatch]) {
    let count = round_robin.match_count(teams.len());
    own.split_at_checked(count).unwrap_or((own, &[]))
}

/// The results of these matches, or nothing if one isn't over.
fn played(matches: &[&KeptMatch]) -> Option<Vec<Played>> {
    matches.iter().copied().map(result).collect()
}

fn result(one: &KeptMatch) -> Option<Played> {
    Some(Played {
        teams: one.game.teams.clone(),
        score: one.score?,
    })
}

/// Whether one of these matches is for the team, on this day.
pub(crate) fn plays(due: &[DueMatch], team: &TeamId, day: Date) -> bool {
    due.iter().any(|DueMatch { game, .. }| {
        let (first, second) = &game.teams;
        game.date == day && [first, second].contains(&team)
    })
}

#[cfg(test)]
mod tests;
