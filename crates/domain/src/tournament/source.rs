// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::fmt;

use super::TournamentId;
use crate::{Count, Key, TeamId};

/// Some places in an order of teams.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Places<Of = Origin> {
    /// What has these places.
    pub of: Of,
    /// The best place.
    pub from: Count,
    /// The worst place. It can be the same one.
    pub to: Count,
}

/// Where the teams of a stage can come from.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origin {
    /// An earlier stage of the same split.
    Stage(Key),
    /// A split that is over by then.
    Split(SplitPart),
}

/// A split of any tournament, or one stage of it. Both have final places.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SplitPart {
    /// The tournament.
    pub tournament: TournamentId,
    /// The split.
    pub split: Key,
    /// The stage, or nothing for the final places of the whole split.
    pub stage: Option<Key>,
}

/// The final places of parts that are over, from the winner down.
pub type Elsewhere = BTreeMap<SplitPart, Vec<TeamId>>;

/// The teams that a split can have when it starts.
#[derive(Debug, Clone, Copy)]
pub struct Pool<'a> {
    /// Every team of the tournament.
    pub everyone: &'a [TeamId],
    /// Who finished where in the splits that it takes teams from.
    pub elsewhere: &'a Elsewhere,
}

impl<Of> Places<Of> {
    /// How many places these are.
    pub(super) fn width(&self) -> usize {
        self.each().count()
    }

    /// Each place, from the best one.
    pub(super) fn each(&self) -> impl Iterator<Item = usize> + use<Of> {
        self.from.get()..=self.to.get()
    }

    /// The teams in these places, if there are that many.
    pub(super) fn take<'a>(&self, teams: &'a [TeamId]) -> Option<&'a [TeamId]> {
        teams.get(self.from.get() - 1..self.to.get())
    }
}

impl From<SplitPart> for Origin {
    fn from(part: SplitPart) -> Self {
        Self::Split(part)
    }
}

impl Origin {
    /// The other split, if it is one.
    pub(super) const fn outside(&self) -> Option<&SplitPart> {
        match self {
            Self::Stage(_) => None,
            Self::Split(part) => Some(part),
        }
    }
}

impl Places {
    /// The same places, if they are in another split.
    pub(super) fn elsewhere(&self) -> Option<Places<SplitPart>> {
        let &Self { ref of, from, to } = self;
        let of = of.outside()?.clone();
        Some(Places { of, from, to })
    }
}

impl SplitPart {
    /// A stage of the same split.
    pub(super) fn sibling(&self, stage: &Key) -> Self {
        Self {
            stage: Some(stage.clone()),
            ..self.clone()
        }
    }
}

impl Places<SplitPart> {
    /// The teams in these places, once that part is over.
    #[must_use]
    pub fn teams<'a>(&self, elsewhere: &'a Elsewhere) -> Option<&'a [TeamId]> {
        self.take(elsewhere.get(&self.of)?)
    }
}

/// A stage of the same split has only its key.
impl fmt::Display for Origin {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stage(key) => key.fmt(formatter),
            Self::Split(part) => part.fmt(formatter),
        }
    }
}

/// As the name of a match begins, such as `tournament:cbloko/cup`.
impl fmt::Display for SplitPart {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}/{}", self.tournament, self.split)?;
        match &self.stage {
            Some(stage) => write!(formatter, "/{stage}"),
            None => Ok(()),
        }
    }
}
