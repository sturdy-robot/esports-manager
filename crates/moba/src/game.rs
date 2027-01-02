// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{Chance, Mood, PlayerId};

use crate::LineUp;

/// How often the better team wins one game, for each lead in OVR. The match
/// spec has the table. Out of a thousand.
const CHANCES: [(u32, u32); 4] = [(0, 500), (5, 650), (10, 800), (20, 950)];

/// How good a team is today: the average of its starters, with their mood. It
/// counts hundredths of an OVR point, so one player's mood matters too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Strength(u32);

impl Strength {
    const POINT: u32 = 100;

    /// Adds each starter's mood. A team without players counts as 0.
    #[must_use]
    pub fn new(line_up: &LineUp<'_>, mood: impl Fn(&PlayerId) -> Mood) -> Self {
        let today = line_up.starters.iter().map(|member| {
            let points = mood(member.id).ovr();
            member.ovr.saturating_add_signed(points)
        });
        let sum = today.sum::<u32>() * Self::POINT;
        let count = u32::try_from(line_up.starters.len()).unwrap_or(u32::MAX);
        Self(sum.checked_div(count).unwrap_or(0))
    }

    /// How often this team wins one game against another.
    ///
    /// This stands in for the match engine: only the strength of both teams
    /// counts.
    #[must_use]
    pub fn chance_against(self, other: Self) -> Chance {
        let better = Chance::out_of_1000(better_wins(self.0.abs_diff(other.0)));
        if self >= other {
            better
        } else {
            better.against()
        }
    }
}

/// Goes straight from one line of the table to the next. A lead over the last
/// one changes nothing more, so an upset can always happen.
fn better_wins(lead: u32) -> u32 {
    let lines = CHANCES.iter().zip(CHANCES.iter().skip(1));
    let gained: u32 = lines
        .map(|((from, low), (to, high))| {
            let (from, to) = (from * Strength::POINT, to * Strength::POINT);
            let part = lead.clamp(from, to) - from;
            (high - low) * part / (to - from)
        })
        .sum();
    Chance::ALWAYS / 2 + gained
}

#[cfg(test)]
mod tests {
    use domain::{Morale, Name, PlayerId};
    use rand_chacha::ChaCha8Rng;
    use rand_chacha::rand_core::SeedableRng;

    use super::{Strength, better_wins};
    use crate::test_player::player;
    use crate::{LineUp, Member, Role, Skills, Weights};

    /// A team whose starters are this good, with the morale of the first one.
    fn team<const COUNT: usize>(ovrs: [u32; COUNT], first: i64) -> Strength {
        let role = Role {
            name: Name::new("Mid").unwrap(),
            place: 1,
            weights: Weights::new(Skills::all(1)).unwrap(),
        };
        let player = player(None, "role:mid", 50);
        let ids: Vec<PlayerId> = (0..COUNT)
            .map(|number| format!("player:p{number}").parse().unwrap())
            .collect();
        let starters = ids.iter().zip(ovrs).map(|(id, ovr)| Member {
            id,
            player: &player,
            role: &role,
            ovr,
        });
        let line_up = LineUp {
            starters: starters.collect(),
            substitutes: Vec::new(),
        };
        Strength::new(&line_up, |id| {
            let is_first = ids.first() == Some(id);
            Morale::new(if is_first { first } else { 50 })
                .unwrap()
                .into()
        })
    }

    fn times(first: Strength, second: Strength) -> u32 {
        first.chance_against(second).times()
    }

    #[test]
    fn a_bigger_lead_wins_more_often() {
        let leads = [0, 1, 5, 7, 10, 15, 20, 98];
        let chances = [500, 530, 650, 710, 800, 875, 950, 950];
        assert_eq!(leads.map(|lead| better_wins(lead * 100)), chances);
    }

    #[test]
    fn two_teams_share_every_chance() {
        let (strong, weak) = (team([80], 50), team([70], 50));
        assert_eq!((times(strong, weak), times(weak, strong)), (800, 200));
        assert_eq!(times(strong, strong), 500);
        let nobody = team([], 50);
        assert_eq!((times(nobody, nobody), times(weak, nobody)), (500, 950));
    }

    // spec: PLYR-019
    #[test]
    fn the_morale_of_one_player_counts() {
        let okay = team([70; 5], 50);
        let chances = [0, 20, 50, 60, 80].map(|first| times(team([70; 5], first), okay));
        assert_eq!(chances, [488, 494, 500, 506, 512]);
    }

    // spec: PLYR-019
    #[test]
    fn a_happy_team_beats_an_unhappy_one_more_often() {
        assert_eq!(times(team([70], 90), team([70], 10)), 620);
        // A player can't be worse than nothing.
        assert_eq!(team([1], 0), team([0], 50));
    }

    // spec: MTCH-001
    #[test]
    fn the_better_team_wins_as_often_as_it_should() {
        let chance = team([80], 50).chance_against(team([70], 50));
        let mut random = ChaCha8Rng::seed_from_u64(7);
        let wins = (0..1000).filter(|_| chance.happens(&mut random)).count();
        // If this fails, every save gets other results from now on.
        assert_eq!(wins, 805);
    }
}
