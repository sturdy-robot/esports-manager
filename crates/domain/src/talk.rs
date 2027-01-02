// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a 1on1 changes. The user can learn how to talk to each player, but nobody
//! is the same every day, so no answer is ever certain.

use rand::{Rng, RngExt};

use crate::variation::about;
use crate::{Morale, Personality, Trait, Trust};

/// How many talks the coach can start in one day.
pub const TALKS_A_DAY: usize = 2;

/// What a talk is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Topic {
    /// The team keeps losing.
    LosingStreak,
    /// The team beat a much better one.
    SurpriseWin,
    /// A rival provoked the player. The coach starts this one.
    Provoked,
    /// The same, and it hurt them.
    HurtByRival,
}

impl Topic {
    /// Every one of them.
    pub const ALL: [Self; 4] = [
        Self::LosingStreak,
        Self::SurpriseWin,
        Self::Provoked,
        Self::HurtByRival,
    ];

    /// Whether the coach starts the talk, and not the player.
    #[must_use]
    pub const fn is_up_to_coach(self) -> bool {
        matches!(self, Self::Provoked | Self::HurtByRival)
    }
}

/// How the coach talks to a player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Approach {
    /// Lets them speak.
    Listen,
    /// Lifts them up.
    Encourage,
    /// Says what is wrong.
    BeDirect,
    /// Asks for more.
    DemandMore,
}

/// How a talk ended, from the best to the worst.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    /// It was what they needed.
    Great,
    /// It helped.
    Good,
    /// It didn't help.
    Cold,
    /// It made things worse.
    Bad,
    /// The coach never answered.
    Ignored,
}

/// The one that the coach talks to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Listener {
    /// What they are like.
    pub personality: Personality,
    /// How much they believe in the coach.
    pub trust: Trust,
}

/// How good or bad the day of a talk is for the player. Nothing shows it to the
/// user, and it counts the same for every approach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Day(i32);

impl Day {
    /// The best day. The worst is as far below zero.
    const BEST: i32 = 60;

    /// Draws one.
    #[must_use]
    pub fn draw(random: &mut impl Rng) -> Self {
        Self(random.random_range(-Self::BEST..=Self::BEST))
    }
}

/// What a coach gains in a talk that goes a little better.
const LITTLE_BETTER: i32 = 40;
const GREAT: i32 = 75;
const BAD: i32 = -75;

impl Approach {
    /// How a talk ends. `is_better` is for a coach whose talks go a little better.
    #[must_use]
    pub fn outcome(self, topic: Topic, listener: Listener, is_better: bool, day: Day) -> Outcome {
        let Day(luck) = day;
        let Listener { personality, trust } = listener;
        let (likes, dislikes) = self.sides(personality);
        let fits = 2 * (i32::from(u8::from(likes)) - i32::from(u8::from(dislikes)));
        let trusts = i32::from(u8::from(trust)) - i32::from(u8::from(Trust::START));
        let bonus = if is_better { LITTLE_BETTER } else { 0 };
        match fits + trusts + bonus + luck + self.at_such_a_time(topic) {
            GREAT.. => Outcome::Great,
            0.. => Outcome::Good,
            BAD.. => Outcome::Cold,
            _ => Outcome::Bad,
        }
    }

    /// Who likes to be talked to this way, and who doesn't.
    fn sides(self, personality: Personality) -> (Trait, Trait) {
        match self {
            Self::Listen => (personality.sociability, personality.ambition),
            Self::Encourage => (personality.ego, personality.work_ethic),
            Self::BeDirect => (personality.work_ethic, personality.temper),
            Self::DemandMore => (personality.ambition, personality.ego),
        }
    }

    fn at_such_a_time(self, topic: Topic) -> i32 {
        match (topic, self) {
            (_, Self::Encourage) | (Topic::LosingStreak, Self::Listen) => 25,
            (Topic::LosingStreak | Topic::HurtByRival, Self::BeDirect)
            | (Topic::SurpriseWin, Self::Listen | Self::DemandMore)
            | (Topic::HurtByRival, Self::Listen)
            | (Topic::Provoked, _) => 0,
            (Topic::SurpriseWin, Self::BeDirect) | (Topic::HurtByRival, Self::DemandMore) => -25,
            (Topic::LosingStreak, Self::DemandMore) => -50,
        }
    }
}

impl Outcome {
    /// The player's morale after the talk.
    #[must_use]
    pub fn morale(self, before: Morale, random: &mut impl Rng) -> Morale {
        let usual = match self {
            Self::Great => 20,
            Self::Good => 10,
            Self::Cold => -5,
            Self::Bad => -15,
            Self::Ignored => -10,
        };
        before.plus(about(usual, random))
    }

    /// Their trust in the coach after the talk.
    #[must_use]
    pub fn trust(self, before: Trust, random: &mut impl Rng) -> Trust {
        let usual = match self {
            Self::Great => 8,
            Self::Good => 4,
            Self::Cold => -3,
            Self::Bad => -8,
            Self::Ignored => -10,
        };
        before.plus(about(usual, random))
    }
}

#[cfg(test)]
mod tests {
    use super::{Approach, Day, Listener, Outcome, Topic};
    use crate::variation::tests::range;
    use crate::{Morale, Personality, Trait, Trust};

    const APPROACHES: [Approach; 4] = [
        Approach::Listen,
        Approach::Encourage,
        Approach::BeDirect,
        Approach::DemandMore,
    ];

    /// Neither a good nor a bad one.
    const USUAL: Day = Day(0);

    fn listener(trust: i64, change: impl FnOnce(&mut Personality)) -> Listener {
        let middle = Trait::new(50).unwrap();
        let mut personality = Personality {
            ambition: middle,
            loyalty: middle,
            temper: middle,
            work_ethic: middle,
            ego: middle,
            sociability: middle,
        };
        change(&mut personality);
        Listener {
            personality,
            trust: Trust::new(trust).unwrap(),
        }
    }

    fn all(topic: Topic, listener: Listener) -> [Outcome; 4] {
        APPROACHES.map(|approach| approach.outcome(topic, listener, false, USUAL))
    }

    #[test]
    fn a_coach_only_starts_talks_about_provocations() {
        let own = Topic::ALL.into_iter().filter(|one| one.is_up_to_coach());
        assert!(own.eq([Topic::Provoked, Topic::HurtByRival]));
    }

    #[test]
    fn the_situation_counts() {
        let someone = listener(50, |_| ());
        let (good, cold) = (Outcome::Good, Outcome::Cold);
        assert_eq!(all(Topic::LosingStreak, someone), [good, good, good, cold]);
        assert_eq!(all(Topic::SurpriseWin, someone), [good, good, cold, good]);
        assert_eq!(all(Topic::Provoked, someone), [good; 4]);
        assert_eq!(all(Topic::HurtByRival, someone), [good, good, good, cold]);
    }

    // spec: TALK-008
    #[test]
    fn the_right_approach_depends_on_the_person() {
        let high = Trait::new(90).unwrap();
        let low = Trait::new(10).unwrap();
        let hungry = listener(50, |one| {
            one.ambition = high;
            one.ego = low;
        });
        let proud = listener(50, |one| {
            one.ambition = low;
            one.ego = high;
        });
        let losing = |one| all(Topic::LosingStreak, one);
        let [listens, encouraged, direct, demanded] = losing(hungry);
        assert_eq!((listens, encouraged), (Outcome::Cold, Outcome::Cold));
        assert_eq!((direct, demanded), (Outcome::Good, Outcome::Great));
        let expected = [Outcome::Great, Outcome::Great, Outcome::Good, Outcome::Bad];
        assert_eq!(losing(proud), expected);
    }

    #[test]
    fn hard_work_and_temper_change_how_someone_takes_criticism() {
        let (high, low) = (Trait::new(90).unwrap(), Trait::new(10).unwrap());
        let direct = |one| Approach::BeDirect.outcome(Topic::LosingStreak, one, false, USUAL);
        assert_eq!(
            direct(listener(50, |one| one.work_ethic = high)),
            Outcome::Great
        );
        assert_eq!(direct(listener(50, |one| one.temper = high)), Outcome::Bad);
        assert_eq!(direct(listener(50, |one| one.temper = low)), Outcome::Great);
        let listen = listener(50, |one| one.sociability = low);
        assert_eq!(
            Approach::Listen.outcome(Topic::SurpriseWin, listen, false, USUAL),
            Outcome::Bad
        );
    }

    #[test]
    fn trust_makes_any_approach_better() {
        let demand = |trust, is_better| {
            let one = listener(trust, |_| ());
            Approach::DemandMore.outcome(Topic::LosingStreak, one, is_better, USUAL)
        };
        let outcomes = [0, 24, 25, 99, 100].map(|trust| demand(trust, false));
        let (good, cold, bad) = (Outcome::Good, Outcome::Cold, Outcome::Bad);
        assert_eq!(outcomes, [bad, bad, cold, cold, good]);
        // A coach whose talks go better needs less of it.
        assert_eq!((demand(59, true), demand(60, true)), (cold, good));
    }

    #[test]
    fn a_great_talk_is_just_over_the_line() {
        let encourage = |ego| {
            let one = listener(50, |one| one.ego = Trait::new(ego).unwrap());
            Approach::Encourage.outcome(Topic::SurpriseWin, one, false, USUAL)
        };
        assert_eq!(
            (encourage(74), encourage(75)),
            (Outcome::Good, Outcome::Great)
        );
    }

    #[test]
    fn a_day_is_up_to_60_points_better_or_worse() {
        let (Day(worst), Day(best)) = (Day(-60), Day(60));
        assert_eq!(
            range(|random| {
                let Day(luck) = Day::draw(random);
                luck
            }),
            (worst, best)
        );
    }

    // spec: TALK-013
    #[test]
    fn the_same_answer_can_end_differently() {
        let likes = listener(50, |one| one.sociability = Trait::new(65).unwrap());
        let on = |luck| Approach::Listen.outcome(Topic::LosingStreak, likes, false, Day(luck));
        let outcomes = [-60, -55, 19, 20].map(on);
        let (great, good, cold) = (Outcome::Great, Outcome::Good, Outcome::Cold);
        assert_eq!(outcomes, [cold, good, good, great]);
    }

    #[test]
    fn every_outcome_changes_something() {
        let outcomes = [
            Outcome::Great,
            Outcome::Good,
            Outcome::Cold,
            Outcome::Bad,
            Outcome::Ignored,
        ];
        let morale = outcomes.map(|outcome| {
            let (least, most) = range(|random| outcome.morale(Morale::OKAY, random));
            (u8::from(least), u8::from(most))
        });
        let trust = outcomes.map(|outcome| {
            let (least, most) = range(|random| outcome.trust(Trust::START, random));
            (u8::from(least), u8::from(most))
        });
        assert_eq!(morale, [(65, 75), (57, 63), (44, 46), (31, 39), (37, 43)]);
        assert_eq!(trust, [(56, 60), (53, 55), (46, 48), (40, 44), (37, 43)]);
    }
}
