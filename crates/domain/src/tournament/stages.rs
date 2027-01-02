// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::Date;

use super::bad_stage::BadStage;
use super::bracket::{Bracket, BracketMatch};
use super::round_robin::RoundRobin;
use super::source::{Origin, Places, Pool, SplitPart};
use crate::season::weeks_later;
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
    /// The teams that finished earlier stages, or other splits, in these places.
    From(Vec<Places>),
}

/// How a stage is played.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Play {
    /// Everyone against everyone, with a table.
    RoundRobin(RoundRobin),
    /// Matches that lead to other matches.
    Bracket(Bracket),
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
    /// Checks the stages of a tournament with this many teams. [`Links`] checks
    /// what they take from other splits.
    ///
    /// [`Links`]: crate::Links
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

    /// The teams of a stage in seed order, or nothing if something before it still
    /// has to decide one. `places` has the final order of each stage that is over.
    #[must_use]
    pub fn entrants(
        &self,
        stage: &Key,
        pool: Pool<'_>,
        places: &BTreeMap<Key, Vec<TeamId>>,
    ) -> Option<Vec<TeamId>> {
        match &self.stages.get(stage)?.entrants {
            Entrants::Everyone => Some(pool.everyone.to_vec()),
            Entrants::From(sources) => {
                let taken = sources.iter().map(|source| {
                    source.take(match &source.of {
                        Origin::Stage(stage) => places.get(stage)?,
                        Origin::Split(part) => pool.elsewhere.get(part)?,
                    })
                });
                Some(taken.collect::<Option<Vec<_>>>()?.concat())
            }
        }
    }

    /// The final places of the whole split, once every stage is over: those of the
    /// last stage first, then the teams that fell in each earlier one.
    #[must_use]
    pub fn ranking(&self, places: &BTreeMap<Key, Vec<TeamId>>) -> Option<Vec<TeamId>> {
        let stages = self.stages.iter().map(|(key, _)| places.get(key));
        let stages = stages.collect::<Option<Vec<_>>>()?;
        let mut known = BTreeSet::new();
        let all = stages.into_iter().rev().flatten();
        Some(all.filter(|team| known.insert(*team)).cloned().collect())
    }

    /// How many teams play in the split, which is how many final places it has.
    #[must_use]
    pub fn team_count(&self) -> usize {
        let whole = self.stages.iter().filter(|(_, stage)| stage.is_everyone());
        let whole = whole.filter_map(|(key, _)| self.span(key));
        let everyone = whole.map(|span| span.teams).max().unwrap_or(0);
        let sources = self.stages.iter().flat_map(|(_, stage)| stage.sources());
        let arrivals: BTreeSet<_> = sources
            .filter(|places| places.of.outside().is_some())
            .flat_map(|places| places.each().map(|place| (&places.of, place)))
            .collect();
        everyone + arrivals.len()
    }

    /// Every other split that it takes teams from.
    pub fn outside(&self) -> impl Iterator<Item = &SplitPart> {
        let sources = self.stages.iter().flat_map(|(_, stage)| stage.sources());
        sources.filter_map(|places| places.of.outside())
    }

    /// When a stage is played, and by how many teams.
    #[must_use]
    pub fn span(&self, stage: &Key) -> Option<Span> {
        self.spans.get(stage).copied()
    }

    /// The first and the last day with a match.
    #[must_use]
    pub fn days(&self) -> Option<(Date, Date)> {
        let starts = self.spans.values().map(|span| span.starts).min()?;
        let ends = self.spans.values().map(|span| span.ends).max()?;
        Some((starts, ends))
    }

    /// The same stages, this many weeks later.
    #[must_use]
    pub(super) fn moved(self, weeks: i32) -> Self {
        let Self { stages, mut spans } = self;
        for Span { starts, ends, .. } in spans.values_mut() {
            *starts = weeks_later(*starts, weeks);
            *ends = weeks_later(*ends, weeks);
        }
        let stages = stages.map(|stage| Stage {
            play: stage.play.moved(weeks),
            ..stage
        });
        Self { stages, spans }
    }
}

impl Stage {
    /// Where its teams come from, unless it is for everyone.
    pub(super) fn sources(&self) -> &[Places] {
        match &self.entrants {
            Entrants::Everyone => &[],
            Entrants::From(sources) => sources,
        }
    }

    pub(super) fn is_everyone(&self) -> bool {
        self.entrants == Entrants::Everyone
    }
}

impl Play {
    fn moved(self, weeks: i32) -> Self {
        match self {
            Self::RoundRobin(one) => Self::RoundRobin(RoundRobin {
                starts: weeks_later(one.starts, weeks),
                ..one
            }),
            Self::Bracket(Bracket { matches, ranking }) => Self::Bracket(Bracket {
                matches: matches.map(|game| BracketMatch {
                    date: weeks_later(game.date, weeks),
                    ..game
                }),
                ranking,
            }),
        }
    }
}

fn check(teams: usize, stage: &Stage, before: &BTreeMap<Key, Span>) -> Result<Span, BadStage> {
    let teams = match &stage.entrants {
        Entrants::Everyone => teams,
        Entrants::From(sources) => count(sources, before)?,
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
    for Places { of, .. } in stage.sources() {
        let last = match of {
            Origin::Stage(stage) => before.get(stage).map(|span| span.ends),
            // Only the whole world knows when another split ends.
            Origin::Split(_) => None,
        };
        if let Some(ends) = last.filter(|ends| *ends >= starts) {
            let of = of.clone();
            return Err(BadStage::TooEarly { of, ends });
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
    for Places { of, from, to } in sources {
        let stage = match of {
            Origin::Stage(stage) => stage,
            // Only the whole world knows how many places it has.
            Origin::Split(part) if from > to => return Err(BadStage::Backwards(part.clone())),
            Origin::Split(_) => continue,
        };
        let known = before.get(stage);
        let most = known
            .ok_or_else(|| BadStage::NoSuchStage(stage.clone()))?
            .teams;
        if from > to || to.get() > most {
            let of = of.clone();
            return Err(BadStage::NoSuchPlaces { of, most });
        }
    }
    each_once(sources)
}

/// How many places these are. None can be there twice.
pub(super) fn each_once<Of>(sources: &[Places<Of>]) -> Result<usize, BadStage>
where
    Of: Clone + PartialEq + Into<Origin>,
{
    let mut taken = Vec::new();
    for source in sources {
        for place in source.each() {
            if taken.contains(&(&source.of, place)) {
                let of = source.of.clone().into();
                return Err(BadStage::PlaceTwice { of, place });
            }
            taken.push((&source.of, place));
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
