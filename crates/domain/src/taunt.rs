// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Players who provoke a rival, and how the rival takes it.

use std::collections::BTreeSet;

use jiff::ToSpan;
use jiff::civil::Date;
use rand::{Rng, RngExt};

use crate::variation::about;
use crate::{Chance, Description, Morale, Personality};

/// When a player provokes a rival.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Moment {
    /// In the days before a match between them.
    #[default]
    BeforeMatch,
    /// On the evening after winning one.
    AfterWin,
}

/// A player provokes someone before a match that is at most this many days away.
pub const TAUNT_DAYS: u8 = 3;
/// Nobody provokes anyone twice in this many days.
pub const TAUNT_REST: u8 = 14;
/// Nobody is provoked twice in this many days.
pub const TARGET_REST: u8 = 7;
/// For how many days nobody hears from a player whose coach asked them to stop.
pub const QUIET_DAYS: u8 = 28;

/// Whether someone in a league provokes a rival this evening, when one of these
/// days has a match. `dates` has every match day of the league, also those that are
/// over. It can be before a match, or after one of today.
///
/// It comes to about one a week, or two when the next match is in a bracket. So
/// that it does in any calendar, this looks at how many days of the week around
/// today have a match ahead. The evening after the last one counts half, because
/// often nobody who won may do it again so soon.
#[must_use]
pub fn someone_taunts(
    dates: &BTreeSet<Date>,
    today: Date,
    is_bracket: bool,
    random: &mut impl Rng,
) -> bool {
    let is_before_match = |day: &Date| {
        let mut next = (1..=TAUNT_DAYS).map(|days| day.saturating_add(i32::from(days).days()));
        next.any(|next| dates.contains(&next))
    };
    let share = |day: Date| {
        if is_before_match(&day) {
            2
        } else {
            u32::from(dates.contains(&day))
        }
    };
    if share(today) == 0 {
        return false;
    }
    let week = (-3..=3).map(|days: i32| today.saturating_add(days.days()));
    let days: u32 = week.map(share).sum();
    let a_week = if is_bracket { 4 } else { 2 };
    Chance::out_of_1000(Chance::ALWAYS * a_week / days).happens(random)
}

/// What makes someone more likely to provoke a rival.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rivalry {
    /// Whether their teams are next to each other in the table.
    pub is_close: bool,
    /// Whether their team lost the last match between the two.
    pub has_lost_last: bool,
    /// Whether their team always wins against the other one.
    pub always_wins: bool,
}

/// How much more often someone like this provokes a rival than someone else.
/// Someone modest or calm almost never does.
#[must_use]
pub fn taunt_weight(personality: &Personality, rivalry: Rivalry) -> u64 {
    let Rivalry {
        is_close,
        has_lost_last,
        always_wins,
    } = rivalry;
    let [ego, temper] = [personality.ego, personality.temper].map(|one| u64::from(u8::from(one)));
    let own = (ego * temper).pow(2);
    let is_quiet = is_any(*personality, [Description::Modest, Description::Calm]);
    let own = if is_quiet { own / 10 } else { own };
    let times = |is: bool, times: u64| if is { times } else { 1 };
    own * times(is_close, 2) * times(has_lost_last, 2) * times(always_wins, 3)
}

/// Whether someone who was provoked answers in the same article.
#[must_use]
pub fn answers_taunt(personality: &Personality, random: &mut impl Rng) -> bool {
    let often = if is_any(*personality, [Description::Proud, Description::HotHeaded]) {
        700
    } else if is_any(*personality, [Description::Modest, Description::Calm]) {
        200
    } else {
        400
    };
    Chance::out_of_1000(often).happens(random)
}

/// How someone takes it when a rival provokes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reaction {
    /// They want to win the next match even more.
    Motivated,
    /// They don't care.
    Unmoved,
    /// It hurts them.
    Hurt,
}

impl Reaction {
    /// Every one of them.
    pub const ALL: [Self; 3] = [Self::Motivated, Self::Unmoved, Self::Hurt];

    /// How someone like this takes it.
    #[must_use]
    pub fn draw(personality: &Personality, random: &mut impl Rng) -> Self {
        if is_any(
            *personality,
            [Description::Ambitious, Description::HotHeaded],
        ) {
            return Self::Motivated;
        }
        if is_any(*personality, [Description::Calm]) {
            return Self::Unmoved;
        }
        match random.random_range(0..3) {
            0 => Self::Motivated,
            1 => Self::Unmoved,
            _ => Self::Hurt,
        }
    }

    /// Their morale afterwards.
    #[must_use]
    pub fn morale(self, before: Morale, random: &mut impl Rng) -> Morale {
        match self {
            Self::Motivated | Self::Unmoved => before,
            Self::Hurt => before.plus(about(-4, random)),
        }
    }
}

/// What a coach does about one of their own players who provoked a rival.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stand {
    /// Says that they are right.
    Back,
    /// Asks them to stop for a while.
    ToneDown,
}

impl Stand {
    /// Every one of them.
    pub const ALL: [Self; 2] = [Self::Back, Self::ToneDown];

    /// The player's morale afterwards.
    #[must_use]
    pub fn morale(self, before: Morale, random: &mut impl Rng) -> Morale {
        let usual = match self {
            Self::Back => 4,
            Self::ToneDown => -2,
        };
        before.plus(about(usual, random))
    }
}

fn is_any<const N: usize>(personality: Personality, of: [Description; N]) -> bool {
    let descriptions = personality.descriptions();
    of.iter().any(|one| descriptions.contains(one))
}

/// A match between two teams, as one of them sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Meeting {
    /// Whether it won.
    pub has_won: bool,
    /// Whether it was a final.
    pub is_final: bool,
}

/// How a team did against another one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct History {
    /// Whether it won the last match. Nothing means that they never met.
    pub has_won_last: Option<bool>,
    /// How many matches in a row it has won.
    pub won: usize,
    /// How many of their last finals in a row it has won.
    pub finals: usize,
    /// How much those matches in a row count. A final counts twice.
    weight: usize,
}

impl History {
    /// A run counts from here on.
    const RUN: usize = 3;

    /// Reads it from every match between the two. The newest comes first.
    #[must_use]
    pub fn new(meetings: &[Meeting]) -> Self {
        let won = || meetings.iter().take_while(|one| one.has_won);
        let finals = meetings.iter().filter(|one| one.is_final);
        Self {
            has_won_last: meetings.first().map(|one| one.has_won),
            won: won().count(),
            finals: finals.take_while(|one| one.has_won).count(),
            weight: won().map(|one| if one.is_final { 2 } else { 1 }).sum(),
        }
    }

    /// Whether it wins against the other one so often that everyone talks about it.
    #[must_use]
    pub const fn always_wins(&self) -> bool {
        self.weight >= Self::RUN || self.has_run()
    }

    /// Whether it has a run of matches or of finals that a text can count.
    #[must_use]
    pub const fn has_run(&self) -> bool {
        self.won >= Self::RUN || self.finals * 2 >= Self::RUN
    }
}

#[cfg(test)]
mod tests;
