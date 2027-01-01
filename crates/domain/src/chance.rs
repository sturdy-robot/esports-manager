// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use rand::{Rng, RngExt};

/// How often something happens, out of a thousand times.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Chance(u32);

impl Chance {
    /// It always happens.
    pub const ALWAYS: u32 = 1000;

    /// Makes a chance. A number over a thousand is always.
    #[must_use]
    pub fn out_of_1000(times: u32) -> Self {
        Self(times.min(Self::ALWAYS))
    }

    /// The chance that it doesn't happen.
    #[must_use]
    pub fn against(self) -> Self {
        Self(Self::ALWAYS - self.0)
    }

    /// Out of a thousand.
    #[must_use]
    pub fn times(self) -> u32 {
        self.0
    }

    /// Tries it once.
    #[must_use]
    pub fn happens(self, random: &mut impl Rng) -> bool {
        random.random_ratio(self.0, Self::ALWAYS)
    }
}

#[cfg(test)]
mod tests {
    use rand_chacha::ChaCha8Rng;
    use rand_chacha::rand_core::SeedableRng;

    use super::Chance;

    fn chance(times: u32) -> Chance {
        Chance::out_of_1000(times)
    }

    #[test]
    fn a_chance_is_at_most_a_thousand() {
        assert_eq!(chance(1000).times(), 1000);
        assert_eq!(chance(1001), chance(1000));
        assert_eq!(chance(200).against(), chance(800));
    }

    #[test]
    fn it_happens_as_often_as_it_says() {
        let mut random = ChaCha8Rng::seed_from_u64(7);
        let mut count = |times| {
            let tries = 0..10_000;
            tries.filter(|_| chance(times).happens(&mut random)).count()
        };
        assert_eq!((count(0), count(1000)), (0, 10_000));
        assert!((1900..=2100).contains(&count(200)));
    }
}
