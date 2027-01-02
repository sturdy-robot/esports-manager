// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::cmp::Reverse;

use rand::{Rng, RngExt};

use crate::Skill;

/// How strong one side of a person's character is, from 1 to 99.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Trait(u8);

/// What someone is like. It says nothing about how well they play.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Personality {
    /// How much they want to get far.
    pub ambition: Trait,
    /// How much they want to stay with their team.
    pub loyalty: Trait,
    /// How quickly they get angry.
    pub temper: Trait,
    /// How much they work without being told.
    pub work_ethic: Trait,
    /// How much they think of themselves.
    pub ego: Trait,
    /// How much they like being with others.
    pub sociability: Trait,
}

/// What the user can learn about someone. Nobody ever sees the numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Description {
    /// High ambition.
    Ambitious,
    /// Low ambition.
    EasyGoing,
    /// High loyalty.
    Loyal,
    /// Low loyalty.
    Restless,
    /// High temper.
    HotHeaded,
    /// Low temper.
    Calm,
    /// High work ethic.
    HardWorking,
    /// Low work ethic.
    LaidBack,
    /// High ego.
    Proud,
    /// Low ego.
    Modest,
    /// High sociability.
    TeamPlayer,
    /// Low sociability.
    Reserved,
}

impl Description {
    /// Every one of them.
    pub const ALL: [Self; 12] = [
        Self::Ambitious,
        Self::EasyGoing,
        Self::Loyal,
        Self::Restless,
        Self::HotHeaded,
        Self::Calm,
        Self::HardWorking,
        Self::LaidBack,
        Self::Proud,
        Self::Modest,
        Self::TeamPlayer,
        Self::Reserved,
    ];
}

impl Trait {
    /// The lowest value.
    pub const LEAST: u8 = Skill::LEAST;
    /// The highest value.
    pub const MOST: u8 = Skill::MOST;
    /// From here on, people notice it.
    const HIGH: u8 = 70;
    /// Down from here, people notice that it is missing.
    const LOW: u8 = 30;
    const MIDDLE: u8 = 50;

    /// Makes a value, or nothing if the number is outside the limits. They are
    /// those of a skill.
    #[must_use]
    pub fn new(value: i64) -> Option<Self> {
        Skill::new(value).map(|value| Self(value.into()))
    }

    /// Two dice, so most values are near the middle.
    fn draw(random: &mut impl Rng) -> Self {
        let half = Self::MIDDLE;
        Self(random.random_range(1..=half) + random.random_range(0..half))
    }

    fn distance(self) -> u8 {
        self.0.abs_diff(Self::MIDDLE)
    }
}

impl From<Trait> for u8 {
    fn from(value: Trait) -> Self {
        value.0
    }
}

impl Personality {
    /// Draws what someone is like in one career.
    #[must_use]
    pub fn draw(random: &mut impl Rng) -> Self {
        Self {
            ambition: Trait::draw(random),
            loyalty: Trait::draw(random),
            temper: Trait::draw(random),
            work_ethic: Trait::draw(random),
            ego: Trait::draw(random),
            sociability: Trait::draw(random),
        }
    }

    /// What people notice about them. What stands out most comes first.
    #[must_use]
    pub fn descriptions(&self) -> Vec<Description> {
        let sides = [
            (
                self.ambition,
                Description::Ambitious,
                Description::EasyGoing,
            ),
            (self.loyalty, Description::Loyal, Description::Restless),
            (self.temper, Description::HotHeaded, Description::Calm),
            (
                self.work_ethic,
                Description::HardWorking,
                Description::LaidBack,
            ),
            (self.ego, Description::Proud, Description::Modest),
            (
                self.sociability,
                Description::TeamPlayer,
                Description::Reserved,
            ),
        ];
        let mut noticed: Vec<(Trait, Description)> = sides
            .into_iter()
            .filter_map(|(value, high, low)| match value.0 {
                Trait::HIGH.. => Some((value, high)),
                ..=Trait::LOW => Some((value, low)),
                _ => None,
            })
            .collect();
        noticed.sort_by_key(|(value, _)| Reverse(value.distance()));
        noticed.into_iter().map(|(_, word)| word).collect()
    }
}

#[cfg(test)]
mod tests {
    use rand_chacha::ChaCha8Rng;
    use rand_chacha::rand_core::SeedableRng;

    use super::{Description, Personality, Trait};

    fn someone(values: [i64; 6]) -> Personality {
        let [ambition, loyalty, temper, work_ethic, ego, sociability] =
            values.map(|value| Trait::new(value).unwrap());
        Personality {
            ambition,
            loyalty,
            temper,
            work_ethic,
            ego,
            sociability,
        }
    }

    #[test]
    fn a_trait_goes_from_1_to_99() {
        assert_eq!([0, 100].map(Trait::new), [None, None]);
        assert_eq!(
            [1, 99].map(|value| Trait::new(value).map(u8::from)),
            [Some(1), Some(99)]
        );
    }

    #[test]
    fn what_stands_out_most_comes_first() {
        let words = someone([70, 31, 99, 30, 69, 1]).descriptions();
        let expected = [
            Description::HotHeaded,
            Description::Reserved,
            Description::Ambitious,
            Description::LaidBack,
        ];
        assert_eq!(words, expected);
        let others = someone([30, 70, 30, 70, 70, 70]).descriptions();
        let expected = [
            Description::EasyGoing,
            Description::Loyal,
            Description::Calm,
            Description::HardWorking,
            Description::Proud,
            Description::TeamPlayer,
        ];
        assert_eq!(others, expected);
        let rest = someone([50, 30, 50, 50, 30, 50]).descriptions();
        assert_eq!(rest, [Description::Restless, Description::Modest]);
        assert_eq!(someone([50; 6]).descriptions(), []);
    }

    #[test]
    fn most_people_are_near_the_middle() {
        let mut random = ChaCha8Rng::seed_from_u64(7);
        let values: Vec<u8> = (0..1000)
            .flat_map(|_| {
                let one = Personality::draw(&mut random);
                let Personality {
                    ambition,
                    loyalty,
                    temper,
                    work_ethic,
                    ego,
                    sociability,
                } = one;
                [ambition, loyalty, temper, work_ethic, ego, sociability].map(u8::from)
            })
            .collect();
        let share = |from: u8, to: u8| {
            let count = values.iter().filter(|value| (from..=to).contains(value));
            count.count() * 100 / values.len()
        };
        assert!(values.iter().all(|value| (1..=99).contains(value)));
        assert!((60..=68).contains(&share(31, 69)), "{}", share(31, 69));
        assert!((1..=3).contains(&share(1, 10)) && (1..=3).contains(&share(90, 99)));
    }
}
