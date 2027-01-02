// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::Date;

use super::bad_stage::BadStage;
use super::source::{Origin, Places, SplitPart};
use super::stages::{Stage, each_once};
use super::{Split, TeamList, Tournament, TournamentId};
use crate::{Key, TeamId};

/// Every tournament of a world, and the teams that they take from each other.
#[derive(Debug)]
pub struct Links<'a>(BTreeMap<&'a TournamentId, &'a Tournament>);

/// A list of teams that can't be.
#[derive(Debug, PartialEq, Eq)]
pub struct BadLink {
    /// The split and the stage, or nothing for the list of next season.
    pub stage: Option<(Key, Key)>,
    /// What is wrong with it.
    pub reason: BadStage,
}

/// Teams that a source can bring.
#[derive(Clone)]
enum Arrivals {
    /// Every team of this tournament.
    Everyone(TournamentId),
    /// Some of another split.
    Some(Places<SplitPart>),
}

impl<'a> Links<'a> {
    /// Looks at these tournaments.
    pub fn new(all: impl IntoIterator<Item = (&'a TournamentId, &'a Tournament)>) -> Self {
        Self(all.into_iter().collect())
    }

    /// What is wrong with the places that a tournament takes from other splits, at
    /// most one thing in each list.
    #[must_use]
    pub fn check(&self, id: &TournamentId) -> Vec<BadLink> {
        let Some(tournament) = self.0.get(id) else {
            return Vec::new();
        };
        let mut all = Vec::new();
        for (split, _) in tournament.splits.iter() {
            let whole = SplitPart {
                tournament: id.clone(),
                split: split.clone(),
                stage: None,
            };
            for (here, key, stage) in self.stages(&whole) {
                let reason = self.stage(&here, stage).err();
                all.extend(reason.map(|reason| BadLink {
                    stage: Some((split.clone(), key.clone())),
                    reason,
                }));
            }
        }
        let next = tournament.next_season.as_ref();
        let next = next.and_then(|sources| self.next_season(&tournament.teams, sources).err());
        all.extend(next.map(|reason| BadLink {
            stage: None,
            reason,
        }));
        all
    }

    fn stage(&self, here: &SplitPart, stage: &Stage) -> Result<(), BadStage> {
        let starts = self.size(here).map(|(_, starts, _)| starts);
        for places in stage.sources().iter().filter_map(Places::elsewhere) {
            let ends = self.exist(&places)?;
            // It also comes too early, but no other date would help.
            if self.behind(&places.of).contains(here) {
                return Err(BadStage::Circle(places.of));
            }
            if starts.is_some_and(|starts| ends >= starts) {
                let of = places.of.into();
                return Err(BadStage::TooEarly { of, ends });
            }
        }
        let sources = stage.sources().iter();
        let sources = sources.map(|places| (places.of.clone(), self.arrivals(here, places)));
        self.each_team_once(&sources.collect::<Vec<_>>())
    }

    fn next_season(&self, teams: &TeamList, sources: &[Places<SplitPart>]) -> Result<(), BadStage> {
        for places in sources {
            self.exist(places)?;
        }
        let (room, found) = (teams.as_slice().len(), each_once(sources)?);
        if found != room {
            return Err(BadStage::Room { room, found });
        }
        let sources = sources.iter().cloned();
        let sources =
            sources.map(|places| (places.of.clone().into(), vec![Arrivals::Some(places)]));
        self.each_team_once(&sources.collect::<Vec<_>>())
    }

    /// The last day of that part, if it has these places.
    fn exist(&self, Places { of, from, to }: &Places<SplitPart>) -> Result<Date, BadStage> {
        if from > to {
            return Err(BadStage::Backwards(of.clone()));
        }
        let Some((most, _, ends)) = self.size(of) else {
            return Err(BadStage::NoSuchSplit(of.clone()));
        };
        if to.get() > most {
            let of = of.clone().into();
            return Err(BadStage::NoSuchPlaces { of, most });
        }
        Ok(ends)
    }

    /// How many places a part has, and its first and last day.
    fn size(&self, part: &SplitPart) -> Option<(usize, Date, Date)> {
        let stages = &self.split(part)?.stages;
        let Some(stage) = &part.stage else {
            let (starts, ends) = stages.days()?;
            return Some((stages.team_count(), starts, ends));
        };
        let span = stages.span(stage)?;
        Some((span.teams, span.starts, span.ends))
    }

    fn split(&self, part: &SplitPart) -> Option<&'a Split> {
        self.0.get(&part.tournament)?.splits.get(&part.split)
    }

    /// The stage of this part, or every stage of a whole split.
    fn stages(&self, part: &SplitPart) -> Vec<(SplitPart, &'a Key, &'a Stage)> {
        let stages = self.split(part).map(|split| split.stages.all().iter());
        let own = stages.into_iter().flatten();
        let own = own.filter(|(key, _)| part.stage.as_ref().is_none_or(|stage| stage == *key));
        own.map(|(key, stage)| (part.sibling(key), key, stage))
            .collect()
    }

    /// Every stage that decides something about this part, also its own.
    fn behind(&self, part: &SplitPart) -> BTreeSet<SplitPart> {
        let mut all = BTreeSet::new();
        let mut next = vec![part.clone()];
        while let Some(part) = next.pop() {
            let mut stages = self.stages(&part);
            stages.retain(|(here, _, _)| all.insert(here.clone()));
            let sources = stages.iter().flat_map(|(_, _, stage)| stage.sources());
            next.extend(sources.map(|places| match &places.of {
                Origin::Stage(key) => part.sibling(key),
                Origin::Split(other) => other.clone(),
            }));
        }
        all
    }

    /// Every team that can have a place in this part.
    fn teams(&self, part: &SplitPart) -> BTreeSet<&'a TeamId> {
        let stages = self.behind(part).into_iter();
        let whole = stages.filter(|part| {
            let mut stages = self.stages(part).into_iter();
            stages.any(|(_, _, stage)| stage.is_everyone())
        });
        whole
            .flat_map(|part| self.everyone(&part.tournament))
            .collect()
    }

    fn everyone(&self, id: &TournamentId) -> &'a [TeamId] {
        let tournament = self.0.get(id);
        tournament.map_or(&[], |tournament| tournament.teams.as_slice())
    }

    /// Where the teams in these places can come from into the split of `here`.
    fn arrivals(&self, here: &SplitPart, places: &Places) -> Vec<Arrivals> {
        let Origin::Stage(key) = &places.of else {
            return places.elsewhere().map(Arrivals::Some).into_iter().collect();
        };
        let stages = self.stages(&here.sibling(key)).into_iter();
        stages
            .flat_map(|(here, _, stage)| match stage.sources() {
                [] => vec![Arrivals::Everyone(here.tournament)],
                sources => {
                    let all = sources.iter();
                    all.flat_map(|places| self.arrivals(&here, places))
                        .collect()
                }
            })
            .collect()
    }

    /// No team can come from two sources of a list. Two stages of the same split
    /// are fine, because the first one usually says who plays in the second.
    fn each_team_once(&self, sources: &[(Origin, Vec<Arrivals>)]) -> Result<(), BadStage> {
        let pairs = sources.iter().enumerate();
        let mut pairs = pairs.flat_map(|(index, second)| {
            let before = sources.iter().take(index);
            before.map(move |first| (first, second))
        });
        let twice = pairs.find(|((first, ours), (second, theirs))| {
            let are_stages = first.outside().is_none() && second.outside().is_none();
            let mut ours = ours.iter();
            let meets = |one| theirs.iter().any(|other| self.can_meet(one, other));
            !are_stages && ours.any(meets)
        });
        twice.map_or(Ok(()), |((first, _), (second, _))| {
            let both = [first.clone(), second.clone()];
            Err(BadStage::SameTeam(Box::new(both)))
        })
    }

    /// Whether the same team can be in both.
    fn can_meet(&self, one: &Arrivals, other: &Arrivals) -> bool {
        if let (Arrivals::Some(one), Arrivals::Some(other)) = (one, other)
            && one.of == other.of
        {
            return one
                .each()
                .any(|place| other.each().any(|same| same == place));
        }
        let teams = |arrivals: &Arrivals| match arrivals {
            Arrivals::Everyone(id) => self.everyone(id).iter().collect(),
            Arrivals::Some(places) => self.teams(&places.of),
        };
        !teams(one).is_disjoint(&teams(other))
    }
}

#[cfg(test)]
mod tests;
