// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a tournament can hold.

use domain::{BestOf, Count, Date, Key, Name, RegionId, TeamId, TournamentId};
use serde::Deserialize;

use super::{Genders, Things};
use crate::checked::{Checked, Pairs};

/// In `tournaments`: a league, or an event such as a world championship.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Tournament<'a> {
    /// The name people see.
    pub(crate) name: Checked<Name>,
    /// What the name stands for, such as `"League of Korea"`.
    pub(crate) full_name: Option<Checked<Name>>,
    /// The gender of its name, as in a team.
    pub(crate) gender: Option<Genders>,
    /// Its logo. It follows the same rules as a team's.
    pub(crate) logo: Option<String>,
    /// Where it is played, such as `"region:brazil"`. Leave it out for an
    /// international event.
    pub(crate) region: Option<Checked<RegionId>>,
    /// The teams of its first season. An event has none of its own: `[]`.
    pub(crate) teams: Vec<Checked<TeamId>>,
    /// The parts of its year, in order, such as `{"split_1": (...)}`.
    #[serde(borrow)]
    pub(crate) splits: Things<'a>,
    /// The teams of each later season. Leave it out if the same teams play again.
    pub(crate) next_season: Option<Vec<Source>>,
}

/// In `splits`: a part of the year with a champion of its own.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Split<'a> {
    /// The name people see.
    pub(crate) name: Checked<Name>,
    /// What is played, in order, such as `{"regular": RoundRobin(...)}`.
    #[serde(borrow)]
    pub(crate) stages: Things<'a>,
}

/// In `stages`: a part of a split with its own table or bracket.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum Stage {
    /// Every team plays every other team.
    RoundRobin {
        /// The name people see.
        name: Checked<Name>,
        /// Where its teams come from. Leave it out for every team of the
        /// tournament.
        teams: Option<Vec<Source>>,
        /// The first match day, such as `"2027-01-16"`.
        starts: Checked<Date>,
        /// The days of the week with matches, such as `[Saturday, Sunday]`.
        days: Vec<Weekday>,
        /// The most matches in a day.
        matches_a_day: Checked<Count>,
        /// How often two teams meet.
        times: Checked<Count>,
        /// The most games of a match: 1, 3, 5 or 7.
        best_of: Checked<BestOf>,
    },
    /// Each match says where its teams come from.
    Bracket {
        /// The name people see.
        name: Checked<Name>,
        /// Where its teams come from, in seed order. Leave it out for every team
        /// of the tournament.
        teams: Option<Vec<Source>>,
        /// Every match. One can only take teams from those before it.
        matches: Pairs<Checked<Key>, BracketMatch>,
        /// The final places, from the champion down.
        ranking: Vec<Side>,
    },
}

/// In `teams` of a stage, or in `next_season`: where some of the teams come from.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum Source {
    /// Some places of a stage or a whole split.
    Places {
        /// Another tournament, such as `"tournament:cbloko"`. Leave it out for the
        /// same one.
        tournament: Option<Checked<TournamentId>>,
        /// The split, such as `"cup"`. Leave it out for an earlier stage of the
        /// same split.
        split: Option<Checked<Key>>,
        /// The stage, such as `"regular"`. Leave it out for the final places of
        /// the split.
        stage: Option<Checked<Key>>,
        /// The best place.
        from: Checked<Count>,
        /// The worst place.
        to: Checked<Count>,
    },
}

/// In `matches`: a match of a bracket.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BracketMatch {
    /// The day it is played, such as `"2027-02-07"`.
    pub(crate) date: Checked<Date>,
    /// The most games: 1, 3, 5 or 7.
    pub(crate) best_of: Checked<BestOf>,
    /// Who plays, such as `(Seed(1), Winner("first"))`.
    pub(crate) sides: (Side, Side),
}

#[derive(Debug, Deserialize)]
pub(crate) enum Side {
    /// The team in this place of the stage's list.
    Seed(Checked<Count>),
    /// Who wins a match.
    Winner(Checked<Key>),
    /// Who loses a match.
    Loser(Checked<Key>),
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}
