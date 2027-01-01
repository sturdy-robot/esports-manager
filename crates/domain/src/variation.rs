// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Nobody feels exactly the same about the same thing.

use rand::{Rng, RngExt};

/// The points for one person: up to a quarter more or less, so the usual number
/// stays the average.
pub(crate) fn about(points: i8, random: &mut impl Rng) -> i8 {
    let quarter = (points.unsigned_abs() + 2) / 4;
    let quarter = i8::try_from(quarter).unwrap_or(i8::MAX);
    points.saturating_add(random.random_range(-quarter..=quarter))
}

#[cfg(test)]
pub(crate) mod tests {
    use rand_chacha::ChaCha8Rng;
    use rand_chacha::rand_core::SeedableRng;

    use super::about;

    /// The least and the most of many tries.
    pub(crate) fn range<T: Ord>(mut one: impl FnMut(&mut ChaCha8Rng) -> T) -> (T, T) {
        let mut random = ChaCha8Rng::seed_from_u64(7);
        let (mut least, mut most) = (one(&mut random), one(&mut random));
        for _ in 0..500 {
            let next = one(&mut random);
            if next < least {
                least = next;
            } else if next > most {
                most = next;
            }
        }
        (least, most)
    }

    #[test]
    fn a_change_is_up_to_a_quarter_more_or_less() {
        let around = |points| range(|random| about(points, random));
        assert_eq!([around(20), around(-20)], [(15, 25), (-25, -15)]);
        assert_eq!([around(10), around(8)], [(7, 13), (6, 10)]);
        assert_eq!([around(2), around(1), around(0)], [(1, 3), (1, 1), (0, 0)]);
    }
}
