// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::hash;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

/// The random numbers of one use, such as a draw. The same seed and label always
/// give the same numbers, and no other use can change them (ADR 0013).
pub(crate) fn stream(seed: u64, label: &str) -> ChaCha8Rng {
    let mut random = ChaCha8Rng::seed_from_u64(seed);
    random.set_stream(hash(label));
    random
}

#[cfg(test)]
mod tests {
    use rand_chacha::rand_core::Rng;

    use super::stream;

    /// If this fails, every save gets other results from now on.
    #[test]
    fn a_stream_never_changes() {
        assert_eq!(stream(7, "draw:a").next_u64(), 9_702_469_224_688_438_729);
    }

    #[test]
    fn each_use_has_its_own_stream() {
        let first = |seed, label| stream(seed, label).next_u64();
        assert_eq!(first(7, "draw:a"), first(7, "draw:a"));
        assert_ne!(first(7, "draw:a"), first(7, "draw:b"));
        assert_ne!(first(7, "draw:a"), first(8, "draw:a"));
    }
}
