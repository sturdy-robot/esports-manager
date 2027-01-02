// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The tournaments of a season, and how the results of one lead to matches in
//! another.

use std::collections::{BTreeMap, BTreeSet};

use domain::{Elsewhere, Pool, SplitPart, Stages, TeamId, TeamList, Tournament, TournamentId};

use crate::draw::{Matches, Year, final_places};
use crate::results::DayResult;
use crate::{BrokenSave, DueMatch, KeptMatch, NewSeason, Save};

/// A season, as far as someone needed to read it.
pub(crate) struct Calendar {
    seed: u64,
    season: u16,
    open: BTreeMap<TournamentId, (Tournament, Matches)>,
}

impl Calendar {
    pub(crate) fn open(save: &mut dyn Save) -> Result<Self, BrokenSave> {
        Ok(Self {
            seed: save.seed()?,
            season: save.season()?,
            open: BTreeMap::new(),
        })
    }

    /// Reads a tournament, if the save has it.
    fn read(&mut self, save: &mut dyn Save, id: &TournamentId) -> Result<(), BrokenSave> {
        if !self.open.contains_key(id)
            && let Some(kept) = save.tournament(id)?
        {
            self.add(save, id, kept.tournament)?;
        }
        Ok(())
    }

    fn add(
        &mut self,
        save: &mut dyn Save,
        id: &TournamentId,
        tournament: Tournament,
    ) -> Result<(), BrokenSave> {
        let mut matches = Matches::new();
        for (split, _) in tournament.splits.iter() {
            let kept = save.season_matches(id, split, self.season)?;
            matches.insert(split.clone(), kept);
        }
        self.open.insert(id.clone(), (tournament, matches));
        Ok(())
    }

    /// Writes down a result of today, which the save doesn't have yet. A match
    /// without its tournament leads nowhere.
    fn note(
        &mut self,
        save: &mut dyn Save,
        DayResult { due, score, .. }: &DayResult,
    ) -> Result<(), BrokenSave> {
        let id = &due.id;
        self.read(save, &id.tournament)?;
        let season = self.open.get_mut(&id.tournament);
        let split = season.and_then(|(_, matches)| matches.get_mut(&id.split));
        let mut matches = split.into_iter().flatten();
        let one = matches.find(|one| one.stage == id.stage && one.number == id.number);
        if let Some(one) = one {
            one.score = Some(*score);
        }
        Ok(())
    }

    /// The matches that these results make known. None of them was known before.
    pub(crate) fn after(
        &mut self,
        save: &mut dyn Save,
        results: &[DayResult],
    ) -> Result<Vec<DueMatch>, BrokenSave> {
        for one in results {
            self.note(save, one)?;
        }
        let mut ids: BTreeSet<TournamentId> = results
            .iter()
            .map(|one| one.due.id.tournament.clone())
            .collect();
        if self.ends_a_stage(save, results)? {
            let waiting = self.waiting(save, &ids)?;
            ids.extend(waiting);
        }
        let mut all = Vec::new();
        for id in ids {
            all.extend(self.new_matches(save, &id)?);
        }
        Ok(all)
    }

    /// Whether a stage is over with these results.
    fn ends_a_stage(
        &mut self,
        save: &mut dyn Save,
        results: &[DayResult],
    ) -> Result<bool, BrokenSave> {
        let parts = results.iter().map(|DayResult { due, .. }| SplitPart {
            tournament: due.id.tournament.clone(),
            split: due.id.split.clone(),
            stage: Some(due.id.stage.clone()),
        });
        let parts: BTreeSet<SplitPart> = parts.collect();
        Ok(!self.places(save, &parts)?.is_empty())
    }

    /// Opens every tournament that takes teams from one of these.
    fn waiting(
        &mut self,
        save: &mut dyn Save,
        ids: &BTreeSet<TournamentId>,
    ) -> Result<Vec<TournamentId>, BrokenSave> {
        let mut waiting = Vec::new();
        for (id, kept) in save.tournaments()? {
            let waits = |part: &SplitPart| ids.contains(&part.tournament);
            if !kept.tournament.outside().any(waits) {
                continue;
            }
            if !self.open.contains_key(&id) {
                self.add(save, &id, kept.tournament)?;
            }
            waiting.push(id);
        }
        Ok(waiting)
    }

    /// The matches of a tournament that are known by now, and weren't before.
    fn new_matches(
        &mut self,
        save: &mut dyn Save,
        id: &TournamentId,
    ) -> Result<Vec<DueMatch>, BrokenSave> {
        let Some((tournament, _)) = self.open.get(id) else {
            return Ok(Vec::new());
        };
        let needed = tournament.outside().cloned().collect();
        let elsewhere = self.places(save, &needed)?;
        let Some((tournament, matches)) = self.open.get_mut(id) else {
            return Ok(Vec::new());
        };
        let year = Year {
            id,
            tournament,
            season: self.season,
            seed: self.seed,
        };
        let all = year.new_matches(matches, &elsewhere);
        for due in &all {
            let split = matches.entry(due.id.split.clone()).or_default();
            split.push(KeptMatch {
                stage: due.id.stage.clone(),
                number: due.id.number,
                game: due.game.clone(),
                score: None,
            });
        }
        Ok(all)
    }

    /// Who finished where in the splits that these stages take teams from, as far
    /// as it is decided.
    pub(crate) fn elsewhere(
        &mut self,
        save: &mut dyn Save,
        stages: &Stages,
    ) -> Result<Elsewhere, BrokenSave> {
        self.places(save, &stages.outside().cloned().collect())
    }

    /// The final places of each of these parts that is over.
    fn places(
        &mut self,
        save: &mut dyn Save,
        parts: &BTreeSet<SplitPart>,
    ) -> Result<Elsewhere, BrokenSave> {
        let (mut known, mut asked) = (Elsewhere::new(), BTreeSet::new());
        for part in parts {
            self.find(save, part, (&mut known, &mut asked))?;
        }
        known.retain(|part, _| parts.contains(part));
        Ok(known)
    }

    /// Adds the final places of a part to those that are known, if it is over. What
    /// decides its teams comes before it.
    fn find(
        &mut self,
        save: &mut dyn Save,
        part: &SplitPart,
        (known, asked): (&mut Elsewhere, &mut BTreeSet<SplitPart>),
    ) -> Result<(), BrokenSave> {
        // A damaged save could go round in circles.
        if !asked.insert(part.clone()) {
            return Ok(());
        }
        self.read(save, &part.tournament)?;
        let needed: Vec<SplitPart> = self
            .split(part)
            .into_iter()
            .flat_map(|(_, stages, _)| stages.outside().cloned())
            .collect();
        for other in &needed {
            self.find(save, other, (known, asked))?;
        }
        if let Some((everyone, stages, kept)) = self.split(part) {
            let pool = Pool {
                everyone,
                elsewhere: known,
            };
            let mut over = final_places(stages, pool, kept);
            let places = match &part.stage {
                Some(stage) => over.remove(stage),
                None => stages.ranking(&over),
            };
            known.extend(places.map(|places| (part.clone(), places)));
        }
        Ok(())
    }

    /// The teams of the tournament of this part, and the stages and the matches of
    /// its split.
    fn split(&self, part: &SplitPart) -> Option<(&[TeamId], &Stages, &[KeptMatch])> {
        let (tournament, matches) = self.open.get(&part.tournament)?;
        let split = tournament.splits.get(&part.split)?;
        let kept = matches.get(&part.split)?;
        Some((tournament.teams.as_slice(), &split.stages, kept))
    }

    /// The teams of a tournament in the next season.
    fn next_teams(
        &mut self,
        save: &mut dyn Save,
        id: &TournamentId,
        tournament: &Tournament,
    ) -> Result<TeamList, BrokenSave> {
        let Some(sources) = &tournament.next_season else {
            return Ok(tournament.teams.clone());
        };
        let parts = sources.iter().map(|places| places.of.clone()).collect();
        let known = self.places(save, &parts)?;
        let teams: Option<Vec<&[TeamId]>> = sources.iter().map(|one| one.teams(&known)).collect();
        // The checks of a package don't let these happen.
        let broken = |what: &str| BrokenSave {
            detail: format!("{what} in the next season of {id}"),
        };
        let teams = teams.ok_or_else(|| broken("a place is not decided"))?;
        TeamList::new(teams.concat()).map_err(|team| broken(&format!("{team} is twice")))
    }
}

/// The next season, and the matches that everyone knows from its first day.
/// `results` has those of today, which the save doesn't have yet.
pub(crate) fn next_season(
    save: &mut dyn Save,
    results: &[DayResult],
) -> Result<(NewSeason, Vec<DueMatch>), BrokenSave> {
    let mut calendar = Calendar::open(save)?;
    for one in results {
        calendar.note(save, one)?;
    }
    let (now, next) = (calendar.season, calendar.season + 1);
    let seasons = save.seasons()?;
    let weeks = seasons.weeks_to(next) - seasons.weeks_to(now);
    let (mut teams, mut known) = (BTreeMap::new(), Vec::new());
    for (id, kept) in save.tournaments()? {
        let own = calendar.next_teams(save, &id, &kept.tournament)?;
        let tournament = Tournament {
            teams: own.clone(),
            ..kept.tournament.moved(weeks)
        };
        let year = Year {
            id: &id,
            tournament: &tournament,
            season: next,
            seed: calendar.seed,
        };
        known.extend(year.new_matches(&Matches::new(), &Elsewhere::new()));
        teams.insert(id, own);
    }
    let season = NewSeason {
        number: next,
        teams,
    };
    Ok((season, known))
}

#[cfg(test)]
mod tests;
