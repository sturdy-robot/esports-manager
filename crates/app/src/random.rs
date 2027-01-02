// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::hash;
use rand::{Rng, RngExt};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

/// The random numbers of one use, such as a draw. The same seed and label always
/// give the same numbers, and no other use can change them (ADR 0013).
pub(crate) fn stream(seed: u64, label: &str) -> ChaCha8Rng {
    let mut random = ChaCha8Rng::seed_from_u64(seed);
    random.set_stream(hash(label));
    random
}

/// The place of one of these, more often of one with a higher weight. Without any
/// weight there is none.
pub(crate) fn weighted(weights: &[u64], random: &mut impl Rng) -> Option<usize> {
    let total: u64 = weights.iter().sum();
    if total == 0 {
        return None;
    }
    let point = random.random_range(0..total);
    let mut reached = 0;
    weights.iter().position(|weight| {
        reached += weight;
        point < reached
    })
}

#[cfg(test)]
mod tests {
    use rand_chacha::rand_core::Rng;

    use super::{stream, weighted};

    /// If this fails, every save gets other results from now on.
    #[test]
    fn a_stream_never_changes() {
        assert_eq!(stream(7, "draw:a").next_u64(), 9_702_469_224_688_438_729);
    }

    #[test]
    fn a_higher_weight_comes_up_more_often() {
        let count = |weights: &[u64]| {
            let mut random = stream(7, "weights");
            let all: Vec<_> = (0..600).map(|_| weighted(weights, &mut random)).collect();
            [0, 1, 2].map(|place| all.iter().filter(|one| **one == Some(place)).count())
        };
        let [first, never, second] = count(&[1, 0, 2]);
        assert_eq!((first + second, never), (600, 0));
        assert!(first.abs_diff(200) < 50);
        assert_eq!(count(&[]), [0; 3]);
        assert_eq!(count(&[0, 0]), [0; 3]);
    }

    #[test]
    fn each_use_has_its_own_stream() {
        let first = |seed, label| stream(seed, label).next_u64();
        assert_eq!(first(7, "draw:a"), first(7, "draw:a"));
        assert_ne!(first(7, "draw:a"), first(7, "draw:b"));
        assert_ne!(first(7, "draw:a"), first(8, "draw:a"));
    }
}
