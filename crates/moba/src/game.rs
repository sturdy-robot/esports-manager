// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use rand::{Rng, RngExt};

use crate::LineUp;

/// How often the better team wins one game, for each lead in OVR. The match
/// spec has the table. Out of a thousand.
const CHANCES: [(u32, u32); 4] = [(0, 500), (5, 650), (10, 800), (20, 950)];
const ALWAYS: u32 = 1000;

/// Plays one game, and says whether the first team won it.
///
/// This stands in for the match engine: only the OVR of both teams counts. A
/// team without players counts as 0.
#[must_use]
pub fn first_wins(first: &LineUp<'_>, second: &LineUp<'_>, random: &mut impl Rng) -> bool {
    wins_with(first.ovr().unwrap_or(0), second.ovr().unwrap_or(0), random)
}

/// Whether the team with the first OVR wins.
fn wins_with(first: u32, second: u32, random: &mut impl Rng) -> bool {
    let better_wins = random.random_ratio(chance(first.abs_diff(second)), ALWAYS);
    better_wins == (first >= second)
}

/// Goes straight from one line of the table to the next. A lead over the last
/// one changes nothing more, so an upset can always happen.
fn chance(lead: u32) -> u32 {
    let lines = CHANCES.iter().zip(CHANCES.iter().skip(1));
    let gained: u32 = lines
        .map(|((from, low), (to, high))| {
            let part = lead.clamp(*from, *to) - from;
            (high - low) * part / (to - from)
        })
        .sum();
    ALWAYS / 2 + gained
}

#[cfg(test)]
mod tests {
    use rand_chacha::ChaCha8Rng;
    use rand_chacha::rand_core::SeedableRng;

    use super::{chance, first_wins, wins_with};
    use crate::LineUp;

    #[test]
    fn a_bigger_lead_wins_more_often() {
        let leads = [0, 1, 5, 7, 10, 15, 20, 98];
        let chances = [500, 530, 650, 710, 800, 875, 950, 950];
        assert_eq!(leads.map(chance), chances);
    }

    fn wins(first: u32, second: u32, games: u32) -> usize {
        let mut random = ChaCha8Rng::seed_from_u64(7);
        (0..games)
            .filter(|_| wins_with(first, second, &mut random))
            .count()
    }

    // spec: MTCH-001
    #[test]
    fn the_better_team_wins_as_often_as_it_should() {
        for (first, second, fewest, most) in [
            (80, 70, 7700, 8300),
            (70, 80, 1700, 2300),
            (70, 70, 4700, 5300),
        ] {
            let wins = wins(first, second, 10_000);
            assert!((fewest..=most).contains(&wins), "{first}-{second}: {wins}");
        }
    }

    #[test]
    fn two_teams_without_players_are_equal() {
        let nobody = LineUp {
            starters: Vec::new(),
            substitutes: Vec::new(),
        };
        let mut random = ChaCha8Rng::seed_from_u64(7);
        let wins = (0..1000).filter(|_| first_wins(&nobody, &nobody, &mut random));
        assert!((450..=550).contains(&wins.count()));
    }

    /// If this fails, every save gets other results from now on.
    #[test]
    fn the_same_seed_always_gives_the_same_games() {
        assert_eq!(wins(80, 70, 1000), 805);
    }
}
