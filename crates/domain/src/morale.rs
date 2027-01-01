// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use rand::Rng;

use crate::Chance;
use crate::variation::about;

/// How a player feels about the team and their situation, from 0 to 100.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Morale(u8);

/// What the user sees of a player's morale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MoraleStep {
    /// From 0 to 19.
    VeryLow,
    /// From 20 to 39.
    Low,
    /// From 40 to 59.
    Okay,
    /// From 60 to 79.
    High,
    /// From 80 to 100.
    VeryHigh,
}

impl Morale {
    /// The highest morale.
    pub const MOST: u8 = 100;
    /// Where everyone starts, and where morale returns to.
    pub const OKAY: Self = Self(50);
    /// What a result would change if nobody had believed in it. A result is never
    /// that surprising.
    const SWING: u32 = 16;

    /// Makes a morale, or nothing if the number is outside the limits.
    #[must_use]
    pub fn new(points: i64) -> Option<Self> {
        let points = u8::try_from(points).ok()?;
        (points <= Self::MOST).then_some(Self(points))
    }

    /// What the user sees of it.
    #[must_use]
    pub fn step(self) -> MoraleStep {
        match self.0 {
            0..20 => MoraleStep::VeryLow,
            20..40 => MoraleStep::Low,
            40..60 => MoraleStep::Okay,
            60..80 => MoraleStep::High,
            _ => MoraleStep::VeryHigh,
        }
    }

    /// The morale with some points more or less. It never leaves the limits.
    #[must_use]
    pub fn plus(self, points: i8) -> Self {
        Self(self.0.saturating_add_signed(points).min(Self::MOST))
    }

    /// The morale after their team won a match. A win that was likely changes
    /// little. Each player of a team needs their own, because nobody feels exactly
    /// the same.
    #[must_use]
    pub fn after_win(self, chance: Chance, random: &mut impl Rng) -> Self {
        self.plus(about(swing(chance.against()), random))
    }

    /// The morale after their team lost a match. They lose about as much as the
    /// winners gain.
    #[must_use]
    pub fn after_loss(self, chance: Chance, random: &mut impl Rng) -> Self {
        self.plus(about(-swing(chance), random))
    }

    /// The morale on the next day, one point closer to okay.
    #[must_use]
    pub fn next_day(self) -> Self {
        let Self(okay) = Self::OKAY;
        self.plus(match self.0 {
            points if points < okay => 1,
            points if points > okay => -1,
            _ => 0,
        })
    }
}

/// The points that a result moves, from how often the losers would have won.
fn swing(losers: Chance) -> i8 {
    let points = (Morale::SWING * losers.times() + Chance::ALWAYS / 2) / Chance::ALWAYS;
    i8::try_from(points).unwrap_or(i8::MAX)
}

impl From<Morale> for u8 {
    fn from(morale: Morale) -> Self {
        morale.0
    }
}

impl MoraleStep {
    /// The OVR points that it adds in a match.
    #[must_use]
    pub fn ovr(self) -> i32 {
        match self {
            Self::VeryLow => -2,
            Self::Low => -1,
            Self::Okay => 0,
            Self::High => 1,
            Self::VeryHigh => 2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Morale, MoraleStep};
    use crate::Chance;
    use crate::variation::tests::range;

    fn morale(points: i64) -> Morale {
        Morale::new(points).unwrap()
    }

    #[test]
    fn morale_goes_from_0_to_100() {
        assert_eq!([-1, 101].map(Morale::new), [None, None]);
        assert_eq!([0, 100].map(|points| u8::from(morale(points))), [0, 100]);
    }

    #[test]
    fn each_step_has_20_points_and_is_worth_one_ovr_point() {
        let steps = [0, 19, 20, 39, 40, 59, 60, 79, 80, 100];
        let worth = [-2, -2, -1, -1, 0, 0, 1, 1, 2, 2];
        assert_eq!(steps.map(|points| morale(points).step().ovr()), worth);
        assert_eq!(Morale::OKAY.step(), MoraleStep::Okay);
    }

    // spec: PLYR-017
    #[test]
    fn a_surprise_moves_morale_more() {
        let after = |times| {
            let chance = Chance::out_of_1000(times);
            let won = range(|random| Morale::OKAY.after_win(chance, random));
            let lost = range(|random| Morale::OKAY.after_loss(chance.against(), random));
            [won, lost].map(|(least, most)| (u8::from(least), u8::from(most)))
        };
        assert_eq!(after(500), [(56, 60), (40, 44)]);
        assert_eq!(after(950), [(51, 51), (49, 49)]);
        assert_eq!(after(50), [(61, 69), (31, 39)]);
    }

    #[test]
    fn a_result_never_leaves_the_limits() {
        let even = Chance::out_of_1000(500);
        let (won, _) = range(|random| morale(97).after_win(even, random));
        let (_, lost) = range(|random| morale(3).after_loss(even, random));
        assert_eq!((won, lost), (morale(100), morale(0)));
    }

    // spec: PLYR-018
    #[test]
    fn morale_returns_to_okay() {
        let days = |mut one: Morale, days| {
            for _ in 0..days {
                one = one.next_day();
            }
            one
        };
        assert_eq!(days(morale(58), 7), morale(51));
        assert_eq!(days(morale(58), 8), Morale::OKAY);
        assert_eq!(days(morale(42), 8), Morale::OKAY);
        assert_eq!([9, 10].map(|all| days(morale(58), all)), [Morale::OKAY; 2]);
    }
}
