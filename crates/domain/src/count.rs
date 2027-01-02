// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/// A small number of things, or a place in a ranking. It starts at 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Count(u8);

impl Count {
    /// The lowest one.
    pub const LEAST: u8 = 1;
    /// The highest one.
    pub const MOST: u8 = 64;
    /// A single thing, or the first place.
    pub const ONE: Self = Self(1);

    /// Makes a count, or nothing if the number is out of range.
    #[must_use]
    pub fn new(number: i64) -> Option<Self> {
        let number = u8::try_from(number).ok()?;
        (Self::LEAST..=Self::MOST)
            .contains(&number)
            .then_some(Self(number))
    }

    /// The number.
    #[must_use]
    pub fn get(self) -> usize {
        self.0.into()
    }
}

/// How many games a match can have. It is odd, so there is always a winner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct BestOf(u8);

impl BestOf {
    /// A single game.
    pub const ONE: Self = Self(1);

    /// The longest one.
    pub const MOST: u8 = 7;

    /// Makes a length, or nothing if the number is even or out of range.
    #[must_use]
    pub fn new(games: i64) -> Option<Self> {
        let games = u8::try_from(games).ok()?;
        (games % 2 == 1 && games <= Self::MOST).then_some(Self(games))
    }

    /// The most games it can have.
    #[must_use]
    pub const fn games(self) -> u8 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::{BestOf, Count};

    #[test]
    fn a_count_starts_at_one() {
        for number in [1, 64] {
            let count = Count::new(number).unwrap();
            assert_eq!(i64::try_from(count.get()), Ok(number));
        }
        for wrong in [-1, 0, 65, 257] {
            assert_eq!(Count::new(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_match_has_an_odd_number_of_games() {
        for games in [1, 3, 5, 7] {
            assert_eq!(i64::from(BestOf::new(games).unwrap().games()), games);
        }
        for wrong in [-1, 0, 2, 4, 9, 257] {
            assert_eq!(BestOf::new(wrong), None, "{wrong}");
        }
    }
}
