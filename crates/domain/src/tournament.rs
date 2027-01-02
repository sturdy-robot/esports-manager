// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Leagues and events, and who plays whom on which day.

mod bracket;
mod deciding;
mod leads;
mod round_robin;
mod shape;
mod stages;
mod standings;

pub use bracket::{Bracket, BracketMatch, BracketState, Side};
pub use deciding::{Decision, decide, decided_standings};
pub use leads::Lead;
pub use round_robin::{MatchDay, RoundRobin, Weekdays};
pub use shape::{BracketPart, Placed, Round, Way};
pub use stages::{BadStage, Entrants, Places, Play, Span, Stage, Stages};
pub use standings::{Played, Score, Standing, standings};

use jiff::civil::Date;

use crate::{BestOf, Id, Keyed, Kind, Name, RegionId, TeamId, WordGenders};

/// Marks the id of a tournament.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TournamentKind {}

impl Kind for TournamentKind {
    const NAME: &'static str = "tournament";
}

/// Names a tournament, such as `tournament:cbloko`.
pub type TournamentId = Id<TournamentKind>;

/// A league, or an event such as a world championship.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tournament {
    /// What people call it.
    pub name: Name,
    /// What the name stands for, if it is short for something.
    pub full_name: Option<Name>,
    /// The gender of its name, for texts.
    pub genders: WordGenders,
    /// Where it is played, if it belongs to one region.
    pub region: Option<RegionId>,
    /// The teams of its first season.
    pub teams: TeamList,
    /// The parts of its year, in order.
    pub splits: Keyed<Split>,
}

/// A part of a tournament's year, with a winner of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Split {
    /// What people call it.
    pub name: Name,
    /// What is played in it.
    pub stages: Stages,
}

/// Two teams that will play each other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    /// The day.
    pub date: Date,
    /// How long it is.
    pub best_of: BestOf,
    /// Who plays. The first one comes first everywhere.
    pub teams: (TeamId, TeamId),
}

/// Teams in an order that matters. None is there twice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamList(Vec<TeamId>);

impl TeamList {
    /// Makes the list.
    ///
    /// # Errors
    ///
    /// Returns a team that is there twice.
    pub fn new(teams: Vec<TeamId>) -> Result<Self, TeamId> {
        let repeated = teams.iter().enumerate().find(|(index, team)| {
            let mut before = teams.iter().take(*index);
            before.any(|other| other == *team)
        });
        match repeated {
            Some((_, team)) => Err(team.clone()),
            None => Ok(Self(teams)),
        }
    }

    /// Every team.
    #[must_use]
    pub fn as_slice(&self) -> &[TeamId] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::TeamList;
    use crate::TeamId;

    #[test]
    fn a_team_is_there_once() {
        let team = |name| TeamId::new(name).unwrap();
        let (a, b) = (team("a"), team("b"));
        let teams = TeamList::new(vec![b.clone(), a.clone()]).unwrap();
        assert_eq!(teams.as_slice(), [b.clone(), a.clone()]);
        assert_eq!(TeamList::new(vec![a.clone(), b, a.clone()]), Err(a));
    }
}
