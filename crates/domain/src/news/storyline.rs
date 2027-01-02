// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What makes a match worth telling, and which storyline leads.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use rand::{Rng, RngExt};

use crate::{Id, Kind};

use super::listed::{Fact, Party};

/// A storyline about a run comes back when the run is this much longer.
const LONGER: usize = 3;

/// Marks the id of a storyline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StorylineKind {}

impl Kind for StorylineKind {
    const NAME: &'static str = "storyline";
}

/// Names a storyline, such as `storyline:unbeaten_falls`.
pub type StorylineId = Id<StorylineKind>;

/// How much fans talk about a storyline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Size {
    /// For a day.
    Small,
    /// For a few days.
    Big,
    /// It is remembered.
    Huge,
    /// It is part of the league's history, such as a title. Nothing else leads before it.
    Historic,
}

/// Facts that are worth telling when all of them are true.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Storyline<F> {
    size: Size,
    facts: Vec<F>,
    before: BTreeSet<StorylineId>,
}

/// Why facts don't make a storyline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BadStoryline<F> {
    /// It has none.
    NoFacts,
    /// It says the same thing twice.
    Twice(F),
    /// These two are never true together.
    Never(F, F),
}

impl<F: Fact> Storyline<F> {
    /// Makes a storyline. It takes the place of those in `before` when they fit too.
    ///
    /// # Errors
    ///
    /// Returns why no match could ever have it.
    pub fn new(
        size: Size,
        facts: Vec<F>,
        before: BTreeSet<StorylineId>,
    ) -> Result<Self, BadStoryline<F>> {
        check_together(&facts)?;
        Ok(Self {
            size,
            facts,
            before,
        })
    }

    /// How much fans talk about it.
    #[must_use]
    pub const fn size(&self) -> Size {
        self.size
    }

    /// What has to be true.
    #[must_use]
    pub fn facts(&self) -> &[F] {
        &self.facts
    }

    /// The storylines that it takes the place of.
    #[must_use]
    pub const fn before(&self) -> &BTreeSet<StorylineId> {
        &self.before
    }

    /// Which team it is about, by its first fact.
    #[must_use]
    pub fn party(&self) -> Party {
        self.facts.first().map_or(Party::Winner, Fact::party)
    }
}

/// Checks facts that have to be true together.
///
/// # Errors
///
/// Returns why no match could ever have them.
pub fn check_together<F: Fact>(facts: &[F]) -> Result<(), BadStoryline<F>> {
    if facts.is_empty() {
        return Err(BadStoryline::NoFacts);
    }
    let pairs = facts.iter().enumerate().flat_map(|(index, one)| {
        let others = facts.iter().skip(index + 1);
        others.map(move |other| (*one, *other))
    });
    for (one, other) in pairs {
        if one.is_like(&other) {
            return Err(BadStoryline::Twice(one));
        }
        if one.excludes(&other) || other.excludes(&one) {
            return Err(BadStoryline::Never(one, other));
        }
    }
    Ok(())
}

/// The last time that the news told a storyline about a team.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Told {
    /// The number of the article. A higher one is later.
    pub article: u32,
    /// How long the run was, if it was about one.
    pub run: Option<usize>,
}

impl Told {
    /// Whether the same run was news a moment ago. A shorter one is another run.
    fn is_about(self, run: Option<usize>) -> bool {
        let both = self.run.zip(run);
        both.is_some_and(|(told, now)| (told + 1..told + LONGER).contains(&now))
    }
}

/// A storyline that is true for a match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fit<S> {
    /// Who it is about, such as the player that all of its facts share.
    pub subject: S,
    /// How long the run is, if it is about one that can go on.
    pub run: Option<usize>,
}

/// Every storyline worth telling about a match, the one that leads first.
///
/// The biggest comes first, and then the one that was told longest ago. `fits`
/// says whether facts are true together, and `told` when the news told a storyline
/// about the same team.
pub fn worth_telling<'a, F: Fact + 'a, S>(
    all: impl IntoIterator<Item = (&'a StorylineId, &'a Storyline<F>)>,
    fits: impl Fn(&[F]) -> Option<Fit<S>>,
    told: impl Fn(&StorylineId, &Storyline<F>, &S) -> Option<Told>,
    random: &mut impl Rng,
) -> Vec<(&'a StorylineId, Fit<S>)> {
    let fitting: Vec<_> = all
        .into_iter()
        .filter_map(|(id, storyline)| Some((id, storyline, fits(&storyline.facts)?)))
        .collect();
    let replaced: BTreeSet<&StorylineId> = fitting
        .iter()
        .flat_map(|(_, storyline, _)| &storyline.before)
        .collect();
    let mut fresh: Vec<_> = fitting
        .into_iter()
        .filter(|(id, ..)| !replaced.contains(id))
        .filter_map(|(id, storyline, fit)| {
            let told = told(id, storyline, &fit.subject);
            if told.is_some_and(|told| told.is_about(fit.run)) {
                return None;
            }
            let last = told.map(|told| told.article);
            let rank = (Reverse(storyline.size), last, random.random::<u64>());
            Some((rank, (id, fit)))
        })
        .collect();
    fresh.sort_by_key(|(rank, _)| *rank);
    fresh.into_iter().map(|(_, found)| found).collect()
}

#[cfg(test)]
mod tests;
