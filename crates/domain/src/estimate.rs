// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/// What someone from outside knows about a number from 1 to 99: that it is one
/// of these. Both ends are included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Estimate {
    least: u32,
    most: u32,
}

/// How many numbers an estimate has before any scouting.
const WIDE: u32 = 5;

/// How many it has for someone who studies the other teams.
const NARROW: u32 = 3;

impl Estimate {
    /// Hides a number in five. `whose` says what the number is, such as
    /// `ovr player:pavio`, and decides its place among them. The same number of
    /// the same person always gets the same estimate, so looking twice reveals
    /// nothing.
    #[must_use]
    pub fn first(number: u32, whose: &str) -> Self {
        // At either end it moves inwards, because a shorter one would say more.
        let possible = Self { least: 1, most: 99 };
        possible.around(number, WIDE, whose)
    }

    /// Hides a number in three of the five numbers of [`Self::first`]. The number
    /// is as often the first of the three as the second or the third.
    #[must_use]
    pub fn close(number: u32, whose: &str) -> Self {
        Self::first(number, whose).around(number, NARROW, whose)
    }

    /// A part of this one that has the number.
    fn around(self, number: u32, width: u32, whose: &str) -> Self {
        let below = u32::try_from(hash(whose) % u64::from(width)).unwrap_or(0);
        let least = number
            .saturating_sub(below)
            .clamp(self.least, self.most + 1 - width);
        Self {
            least,
            most: least + width - 1,
        }
    }

    /// The lowest number it can be.
    #[must_use]
    pub const fn least(self) -> u32 {
        self.least
    }

    /// The highest number it can be.
    #[must_use]
    pub const fn most(self) -> u32 {
        self.most
    }
}

/// FNV-1a. Rust's own hashes may change with its version, and then every
/// estimate would move.
fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{Estimate, hash};

    fn people() -> impl Iterator<Item = String> {
        (0..50).map(|number| format!("ovr player:p{number}"))
    }

    // spec: PLYR-010
    #[test]
    fn the_number_can_be_anywhere_in_its_estimate() {
        let estimates = people().map(|whose| {
            let estimate = Estimate::first(81, &whose);
            assert_eq!(estimate, Estimate::first(81, &whose));
            (estimate.least(), estimate.most())
        });
        let expected = [(77, 81), (78, 82), (79, 83), (80, 84), (81, 85)];
        assert_eq!(estimates.collect::<BTreeSet<_>>(), expected.into());
    }

    #[test]
    fn an_estimate_has_the_number_and_never_gets_shorter() {
        for number in 1..=99 {
            for whose in people() {
                let estimate = Estimate::first(number, &whose);
                assert!((estimate.least()..=estimate.most()).contains(&number));
                assert_eq!(estimate.most() - estimate.least(), 4);
                assert!(estimate.least() >= 1 && estimate.most() <= 99);
            }
        }
    }

    // spec: GAME-017
    #[test]
    fn a_close_estimate_is_inside_the_first_and_says_nothing_more() {
        let mut places = [0; 3];
        for person in 0..3000 {
            let whose = format!("ovr player:p{person}");
            for number in [1, 50, 81, 99] {
                let (first, close) = (
                    Estimate::first(number, &whose),
                    Estimate::close(number, &whose),
                );
                assert_eq!(close.most() - close.least(), 2);
                assert!((close.least()..=close.most()).contains(&number));
                assert!(first.least() <= close.least() && close.most() <= first.most());
            }
            let place = 81 - Estimate::close(81, &whose).least();
            places[usize::try_from(place).unwrap()] += 1;
        }
        for times in places {
            assert!((900..1100).contains(&times), "{places:?}");
        }
    }

    /// If this fails, every estimate in every career has moved.
    #[test]
    fn the_hash_never_changes() {
        assert_eq!(hash(""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(hash("ovr player:pavio"), 0x7768_e532_548f_4d5a);
    }
}
