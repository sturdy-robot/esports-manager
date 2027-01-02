// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use jiff::civil::Date;

use super::bracket::{Bracket, Side};
use super::round_robin::RoundRobin;
use crate::{Count, Key, Keyed, Name, TeamId};

/// The stages of a split, in order. Every team a stage needs is there in time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stages {
    stages: Keyed<Stage>,
    spans: BTreeMap<Key, Span>,
}

/// A part of a split with its own table or bracket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stage {
    /// What people call it.
    pub name: Name,
    /// Who plays in it.
    pub entrants: Entrants,
    /// How it is played.
    pub play: Play,
}

/// Where the teams of a stage come from, in seed order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entrants {
    /// Every team of the tournament.
    Everyone,
    /// The teams that finished earlier stages in these places.
    From(Vec<Places>),
}

/// Some places of an earlier stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Places {
    /// The stage.
    pub stage: Key,
    /// The best place.
    pub from: Count,
    /// The worst place. It can be the same one.
    pub to: Count,
}

/// How a stage is played.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Play {
    /// Everyone against everyone, with a table.
    RoundRobin(RoundRobin),
    /// Matches that lead to other matches.
    Bracket(Bracket),
}

/// Why a stage can't be played.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum BadStage {
    /// It has too few teams to play, or more than a stage can have.
    TeamCount {
        /// How many it has.
        found: usize,
        /// The most it can have.
        most: u8,
    },
    /// No stage before it has this key.
    NoSuchStage(Key),
    /// An earlier stage doesn't have these places, or the worst comes first.
    NoSuchPlaces {
        /// The earlier stage.
        stage: Key,
        /// How many places it has.
        most: usize,
    },
    /// The same place is in the list twice.
    PlaceTwice {
        /// The earlier stage.
        stage: Key,
        /// The place.
        place: usize,
    },
    /// It starts on a day of the week without matches.
    StartsOnFreeDay,
    /// It starts before its teams are known.
    TooEarly {
        /// The earlier stage.
        stage: Key,
        /// The last day of that stage.
        ends: Date,
    },
    /// No team has this seed, or the match isn't an earlier one.
    NoSuchSide(Side),
    /// A team would be in two places at once.
    SideTwice(Side),
    /// Nothing says what happens to a team.
    SideUnused(Side),
    /// The match isn't on a later day than one it takes a team from.
    MatchTooEarly(Key),
}

/// How many teams a stage has, and its first and last day with a match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// The teams that play in it.
    pub teams: usize,
    /// The first day.
    pub starts: Date,
    /// The last day.
    pub ends: Date,
}

impl Stages {
    /// Checks the stages of a tournament with this many teams.
    ///
    /// # Errors
    ///
    /// Returns the first stage that can't be played, and why.
    pub fn new(teams: usize, stages: Keyed<Stage>) -> Result<Self, (Key, BadStage)> {
        let mut spans = BTreeMap::new();
        for (key, stage) in stages.iter() {
            let span = check(teams, stage, &spans).map_err(|reason| (key.clone(), reason))?;
            spans.insert(key.clone(), span);
        }
        Ok(Self { stages, spans })
    }

    /// The stages, in order.
    #[must_use]
    pub const fn all(&self) -> &Keyed<Stage> {
        &self.stages
    }

    /// The teams of a stage in seed order, or nothing if an earlier stage still
    /// has to decide one. `places` has the final order of each stage that is over.
    #[must_use]
    pub fn entrants(
        &self,
        stage: &Key,
        everyone: &[TeamId],
        places: &BTreeMap<Key, Vec<TeamId>>,
    ) -> Option<Vec<TeamId>> {
        match &self.stages.get(stage)?.entrants {
            Entrants::Everyone => Some(everyone.to_vec()),
            Entrants::From(sources) => {
                let taken = sources.iter().map(|Places { stage, from, to }| {
                    places.get(stage)?.get(from.get() - 1..to.get())
                });
                Some(taken.collect::<Option<Vec<_>>>()?.concat())
            }
        }
    }

    /// When a stage is played, and by how many teams.
    #[must_use]
    pub fn span(&self, stage: &Key) -> Option<Span> {
        self.spans.get(stage).copied()
    }
}

fn check(teams: usize, stage: &Stage, before: &BTreeMap<Key, Span>) -> Result<Span, BadStage> {
    let (teams, sources) = match &stage.entrants {
        Entrants::Everyone => (teams, &[][..]),
        Entrants::From(sources) => (count(sources, before)?, sources.as_slice()),
    };
    let wrong_count = BadStage::TeamCount {
        found: teams,
        most: Count::MOST,
    };
    if !(2..=Count::MOST.into()).contains(&teams) {
        return Err(wrong_count);
    }
    let days = match &stage.play {
        Play::RoundRobin(round_robin) => round_robin_days(round_robin, teams)?,
        Play::Bracket(bracket) => bracket.days(teams)?,
    };
    let first_and_last = days.iter().min().zip(days.iter().max());
    // Two teams always have a match.
    let (&starts, &ends) = first_and_last.ok_or(wrong_count)?;
    for Places { stage, .. } in sources {
        if let Some(Span { ends, .. }) = before.get(stage)
            && *ends >= starts
        {
            return Err(BadStage::TooEarly {
                stage: stage.clone(),
                ends: *ends,
            });
        }
    }
    Ok(Span {
        teams,
        starts,
        ends,
    })
}

/// How many teams the sources give.
fn count(sources: &[Places], before: &BTreeMap<Key, Span>) -> Result<usize, BadStage> {
    let mut taken = Vec::new();
    for Places { stage, from, to } in sources {
        let known = before.get(stage);
        let most = known
            .ok_or_else(|| BadStage::NoSuchStage(stage.clone()))?
            .teams;
        if from > to || to.get() > most {
            return Err(BadStage::NoSuchPlaces {
                stage: stage.clone(),
                most,
            });
        }
        for place in from.get()..=to.get() {
            if taken.contains(&(stage, place)) {
                return Err(BadStage::PlaceTwice {
                    stage: stage.clone(),
                    place,
                });
            }
            taken.push((stage, place));
        }
    }
    Ok(taken.len())
}

fn round_robin_days(round_robin: &RoundRobin, teams: usize) -> Result<Vec<Date>, BadStage> {
    if !round_robin.days.has(round_robin.starts) {
        return Err(BadStage::StartsOnFreeDay);
    }
    let days = round_robin.match_days(teams);
    Ok(days.into_iter().map(|day| day.date).collect())
}

#[cfg(test)]
mod tests;
