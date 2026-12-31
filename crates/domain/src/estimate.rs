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
const WIDTH: u32 = 5;

impl Estimate {
    /// Hides a number in five. `whose` says what the number is, such as
    /// `ovr player:pavio`, and decides its place among them. The same number of
    /// the same person always gets the same estimate, so looking twice reveals
    /// nothing.
    #[must_use]
    pub fn first(number: u32, whose: &str) -> Self {
        let below = u32::try_from(hash(whose) % u64::from(WIDTH)).unwrap_or(0);
        // At either end it moves inwards, because a shorter one would say more.
        let least = number.saturating_sub(below).clamp(1, 100 - WIDTH);
        Self {
            least,
            most: least + WIDTH - 1,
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

    /// If this fails, every estimate in every career has moved.
    #[test]
    fn the_hash_never_changes() {
        assert_eq!(hash(""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(hash("ovr player:pavio"), 0x7768_e532_548f_4d5a);
    }
}
