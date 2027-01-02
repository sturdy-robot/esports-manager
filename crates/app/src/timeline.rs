// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What moves a career forward, and how the steps are kept.

use std::collections::BTreeMap;

use domain::{Date, Morale, PlayerId, TeamList, TournamentId, Trust};
use serde::Serialize;
use specta::Type;

use crate::{
    Article, BrokenSave, DueMatch, Ending, KeptTalk, NotSaved, PlayedMatch, Response, Save, Talk,
};

/// What one step changes in a career.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// The day it is afterwards.
    pub today: Date,
    /// The season that begins on that day, if one does.
    pub new_season: Option<NewSeason>,
    /// The matches that became known. Some of them can also be in `results`.
    pub new_matches: Vec<DueMatch>,
    /// The matches that were played, and how they ended.
    pub results: Vec<PlayedMatch>,
    /// The morale of each player whose morale changed.
    pub morale: BTreeMap<PlayerId, Morale>,
    /// The trust of each player whose trust in the coach changed.
    pub trust: BTreeMap<PlayerId, Trust>,
    /// Someone who asks for a talk. It comes after all the others.
    pub asked: Option<Talk>,
    /// The talks that ended, by their numbers.
    pub endings: Vec<(u32, Ending)>,
    /// A talk that the coach started, which is already over. It comes after all the
    /// others.
    pub held: Option<KeptTalk>,
    /// What the coach did about the provocation in an article, by its number.
    pub response: Option<(u32, Response)>,
    /// What the news wrote. It comes after all the others, in this order.
    pub articles: Vec<Article>,
}

/// A season that begins. Its days follow from those of the first one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSeason {
    /// Which one it is. The first one is 1.
    pub number: u16,
    /// The teams of every tournament.
    pub teams: BTreeMap<TournamentId, TeamList>,
}

impl Step {
    /// A step to this day that changes nothing else.
    #[must_use]
    pub fn on(today: Date) -> Self {
        Self {
            today,
            new_season: None,
            new_matches: Vec::new(),
            results: Vec::new(),
            morale: BTreeMap::new(),
            trust: BTreeMap::new(),
            asked: None,
            endings: Vec::new(),
            held: None,
            response: None,
            articles: Vec::new(),
        }
    }
}

/// Decides the next step from a save, or that there is none.
pub type Plan<'a> = &'a mut dyn FnMut(&mut dyn Save) -> Result<Option<Step>, BrokenSave>;

/// The career in progress, which keeps each step as a new automatic save.
pub trait Timeline {
    /// Takes one step after the other, until the plan has none. Meanwhile nothing
    /// else can use the career or replace it with another. Outside a career, it
    /// does nothing.
    ///
    /// # Errors
    ///
    /// Returns the reason if a step wasn't kept. The ones before it are.
    fn advance(&self, plan: Plan<'_>) -> Result<(), NotMoved>;
}

/// Why time stopped early. The days before the problem are kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum NotMoved {
    /// The save can't be read.
    Damaged {
        /// What is wrong, in English, for a bug report.
        detail: String,
    },
    /// The disk has no space left.
    Full,
    /// The save couldn't be written for another reason.
    Refused,
}

impl From<BrokenSave> for NotMoved {
    fn from(BrokenSave { detail }: BrokenSave) -> Self {
        Self::Damaged { detail }
    }
}

impl From<NotSaved> for NotMoved {
    fn from(reason: NotSaved) -> Self {
        match reason {
            NotSaved::Full => Self::Full,
            NotSaved::Refused => Self::Refused,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::NotMoved;
    use crate::NotSaved;
    use crate::save::fake::broken;

    #[test]
    fn a_step_says_why_it_was_not_kept() {
        assert_eq!(NotMoved::from(NotSaved::Full), NotMoved::Full);
        assert_eq!(NotMoved::from(NotSaved::Refused), NotMoved::Refused);
        let detail = broken().detail;
        assert_eq!(NotMoved::from(broken()), NotMoved::Damaged { detail });
    }
}
