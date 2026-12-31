// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{Id, Kind, Skill};

use crate::Skills;

/// Marks the id of a role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RoleKind {}

impl Kind for RoleKind {
    const NAME: &'static str = "role";
}

/// Names a role, such as `role:mid`.
pub type RoleId = Id<RoleKind>;

/// A job in the line-up, such as mid or support.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role {
    /// Its place in every list of the line-up. The lowest comes first.
    pub place: u8,
    /// What makes a player good at it.
    pub weights: Weights,
}

/// How much each skill counts in a role's OVR. At least one of them counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Weights(Skills<u8>);

impl Weights {
    /// Makes the weights, or nothing if every one is zero.
    #[must_use]
    pub fn new(weights: Skills<u8>) -> Option<Self> {
        weights
            .values()
            .any(|weight| weight > 0)
            .then_some(Self(weights))
    }
}

impl Role {
    /// How good these skills make someone at this role, from 1 to 99.
    #[must_use]
    pub fn ovr(&self, skills: &Skills<Skill>) -> u32 {
        let weights = || self.weights.0.values().map(u32::from);
        let total: u32 = weights().sum();
        let sum: u32 = skills
            .values()
            .zip(weights())
            .map(|(skill, weight)| u32::from(skill) * weight)
            .sum();
        // Half a point rounds up.
        (sum + total / 2) / total
    }
}

#[cfg(test)]
mod tests {
    use domain::{GeneralSkills, Skill};

    use super::{Role, Weights};
    use crate::Skills;

    /// The same value for every skill, to change the ones a test is about.
    fn all<T: Copy>(value: T) -> Skills<T> {
        Skills {
            general: GeneralSkills {
                mentality: value,
                focus: value,
                tilt_resistance: value,
                communication: value,
            },
            laning: value,
            farming: value,
            reflexes: value,
            accuracy: value,
            kiting: value,
            positioning: value,
            improvisation: value,
            support: value,
            objective_control: value,
            game_sense: value,
        }
    }

    fn role(weights: Skills<u8>) -> Role {
        Role {
            place: 1,
            weights: Weights::new(weights).unwrap(),
        }
    }

    fn skill(value: i64) -> Skill {
        Skill::new(value).unwrap()
    }

    #[test]
    fn equal_skills_give_that_ovr_in_every_role() {
        assert_eq!(role(all(7)).ovr(&all(skill(1))), 1);
        assert_eq!(role(all(255)).ovr(&all(skill(99))), 99);
    }

    #[test]
    fn a_skill_counts_as_much_as_its_weight() {
        let weights = Skills {
            laning: 3,
            farming: 1,
            ..all(0)
        };
        let skills = Skills {
            laning: skill(80),
            farming: skill(40),
            ..all(skill(1))
        };
        assert_eq!(role(weights).ovr(&skills), 70);
    }

    #[test]
    fn half_a_point_rounds_up_and_less_rounds_down() {
        let weights = |laning, farming| {
            role(Skills {
                laning,
                farming,
                ..all(0)
            })
        };
        let skills = Skills {
            laning: skill(70),
            farming: skill(71),
            ..all(skill(1))
        };
        assert_eq!(weights(1, 1).ovr(&skills), 71);
        assert_eq!(weights(2, 1).ovr(&skills), 70);
        assert_eq!(weights(1, 2).ovr(&skills), 71);
    }

    #[test]
    fn a_role_needs_a_skill_that_counts() {
        assert_eq!(Weights::new(all(0)), None);
        assert!(
            Weights::new(Skills {
                game_sense: 1,
                ..all(0)
            })
            .is_some()
        );
    }
}
