// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use jiff::civil::Date;

use super::bracket::Side;
use super::source::{Origin, SplitPart};
use crate::Key;

/// Why a stage can't be played. Some of it can also be wrong in a list of next
/// season's teams.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum BadStage {
    /// It has too few teams to play, or more than a stage can have.
    TeamCount {
        /// How many it has.
        found: usize,
        /// The most it can have.
        most: u8,
    },
    /// A bracket, or next season, has room for another number of teams.
    Room {
        /// How many there is room for.
        room: usize,
        /// How many the list has.
        found: usize,
    },
    /// No stage before it has this key.
    NoSuchStage(Key),
    /// That tournament has no such split, or the split has no such stage.
    NoSuchSplit(SplitPart),
    /// There are no such places, or the worst comes first.
    NoSuchPlaces {
        /// What the places are in.
        of: Origin,
        /// How many places it has.
        most: usize,
    },
    /// The worst place comes first. Nobody knows yet how many there are.
    Backwards(SplitPart),
    /// The same place is in the list twice.
    PlaceTwice {
        /// What the place is in.
        of: Origin,
        /// The place.
        place: usize,
    },
    /// The same team could win a place in both, and be in the list twice. They are
    /// in the order of the list.
    SameTeam(Box<[Origin; 2]>),
    /// It starts on a day of the week without matches.
    StartsOnFreeDay,
    /// It starts before its teams are known.
    TooEarly {
        /// What decides them.
        of: Origin,
        /// The last day of that.
        ends: Date,
    },
    /// It waits for a split that waits for this stage.
    Circle(SplitPart),
    /// No team has this seed, or the match isn't an earlier one.
    NoSuchSide(Side),
    /// A team would be in two places at once.
    SideTwice(Side),
    /// Nothing says what happens to a team.
    SideUnused(Side),
    /// The match isn't on a later day than one it takes a team from.
    MatchTooEarly(Key),
}
