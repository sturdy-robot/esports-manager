// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/// How much a player believes in the coach, from 0 to 100.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Trust(u8);

/// What the user sees of a player's trust.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TrustStep {
    /// From 0 to 19.
    None,
    /// From 20 to 39.
    Doubts,
    /// From 40 to 59.
    Some,
    /// From 60 to 79.
    Good,
    /// From 80 to 100.
    Full,
}

impl Trust {
    /// The highest trust.
    pub const MOST: u8 = 100;
    /// Where a player who knows nothing about the coach starts.
    pub const START: Self = Self(50);

    /// Makes a trust, or nothing if the number is outside the limits.
    #[must_use]
    pub fn new(points: i64) -> Option<Self> {
        let points = u8::try_from(points).ok()?;
        (points <= Self::MOST).then_some(Self(points))
    }

    /// The trust with some points more or less. It never leaves the limits.
    #[must_use]
    pub fn plus(self, points: i8) -> Self {
        Self(self.0.saturating_add_signed(points).min(Self::MOST))
    }

    /// The trust after a month, one point closer to where it started.
    #[must_use]
    pub fn next_month(self) -> Self {
        let Self(start) = Self::START;
        self.plus(match self.0 {
            points if points < start => 1,
            points if points > start => -1,
            _ => 0,
        })
    }

    /// What the user sees of it.
    #[must_use]
    pub fn step(self) -> TrustStep {
        match self.0 {
            0..20 => TrustStep::None,
            20..40 => TrustStep::Doubts,
            40..60 => TrustStep::Some,
            60..80 => TrustStep::Good,
            _ => TrustStep::Full,
        }
    }
}

impl From<Trust> for u8 {
    fn from(trust: Trust) -> Self {
        trust.0
    }
}

#[cfg(test)]
mod tests {
    use super::{Trust, TrustStep};

    fn trust(points: i64) -> Trust {
        Trust::new(points).unwrap()
    }

    #[test]
    fn trust_goes_from_0_to_100() {
        assert_eq!([-1, 101].map(Trust::new), [None, None]);
        assert_eq!(trust(98).plus(8), trust(100));
        assert_eq!(trust(4).plus(-8), trust(0));
        assert_eq!(u8::from(Trust::START.plus(-10)), 40);
    }

    #[test]
    fn each_step_has_20_points() {
        let ends = [0, 19, 20, 39, 40, 59, 60, 79, 80, 100];
        let steps = [
            TrustStep::None,
            TrustStep::Doubts,
            TrustStep::Some,
            TrustStep::Good,
            TrustStep::Full,
        ];
        let expected: Vec<TrustStep> = steps.into_iter().flat_map(|step| [step; 2]).collect();
        assert_eq!(ends.map(|points| trust(points).step()).to_vec(), expected);
    }

    #[test]
    fn trust_returns_to_its_start_one_point_a_month() {
        let after = [40, 49, 50, 51, 60].map(|points| trust(points).next_month());
        assert_eq!(after, [41, 50, 50, 50, 59].map(trust));
    }
}
