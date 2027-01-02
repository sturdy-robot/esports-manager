// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{Id, Kind, Name, Skill};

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
    /// What people call it.
    pub name: Name,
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

    /// The weight of each skill.
    #[must_use]
    pub const fn skills(&self) -> &Skills<u8> {
        &self.0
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

/// What a text calls someone with one of the usual roles, for a man and for a
/// woman. Any other role has only the name that its package gives.
///
/// A language that the game doesn't know gets the English words, which most fans
/// use.
#[must_use]
pub fn role_words(role: &RoleId, language: &str) -> Option<[&'static str; 2]> {
    let is_portuguese = language == "pt";
    Some(match role.to_string().as_str() {
        "role:top" => ["top laner"; 2],
        "role:jungle" if is_portuguese => ["caçador", "caçadora"],
        "role:jungle" => ["jungler"; 2],
        "role:mid" => ["mid laner"; 2],
        "role:bot" if is_portuguese => ["atirador", "atiradora"],
        "role:bot" => ["bot laner"; 2],
        "role:support" if is_portuguese => ["suporte"; 2],
        "role:support" => ["support"; 2],
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use domain::{Name, Skill};

    use super::{Role, Weights, role_words};
    use crate::Skills;

    fn role(weights: Skills<u8>) -> Role {
        Role {
            name: Name::new("Mid").unwrap(),
            place: 1,
            weights: Weights::new(weights).unwrap(),
        }
    }

    fn skill(value: i64) -> Skill {
        Skill::new(value).unwrap()
    }

    #[test]
    fn a_role_has_its_own_words_in_a_language() {
        let words = |role: &str, language| {
            let role = format!("role:{role}").parse().unwrap();
            role_words(&role, language).map(|[man, woman]| (man, woman))
        };
        let same = |word| Some((word, word));
        assert_eq!(words("jungle", "pt"), Some(("caçador", "caçadora")));
        assert_eq!(words("bot", "pt"), Some(("atirador", "atiradora")));
        assert_eq!(words("support", "pt"), same("suporte"));
        for language in ["en", "ko"] {
            assert_eq!(words("jungle", language), same("jungler"));
            assert_eq!(words("bot", language), same("bot laner"));
            assert_eq!(words("support", language), same("support"));
        }
        assert_eq!(words("coach", "en"), None);
    }

    #[test]
    fn equal_skills_give_that_ovr_in_every_role() {
        assert_eq!(role(Skills::all(7)).ovr(&Skills::all(skill(1))), 1);
        assert_eq!(role(Skills::all(255)).ovr(&Skills::all(skill(99))), 99);
    }

    #[test]
    fn a_skill_counts_as_much_as_its_weight() {
        let weights = Skills {
            laning: 3,
            farming: 1,
            ..Skills::all(0)
        };
        let skills = Skills {
            laning: skill(80),
            farming: skill(40),
            ..Skills::all(skill(1))
        };
        assert_eq!(role(weights).ovr(&skills), 70);
    }

    #[test]
    fn half_a_point_rounds_up_and_less_rounds_down() {
        let weights = |laning, farming| {
            role(Skills {
                laning,
                farming,
                ..Skills::all(0)
            })
        };
        let skills = Skills {
            laning: skill(70),
            farming: skill(71),
            ..Skills::all(skill(1))
        };
        assert_eq!(weights(1, 1).ovr(&skills), 71);
        assert_eq!(weights(2, 1).ovr(&skills), 70);
        assert_eq!(weights(1, 2).ovr(&skills), 71);
    }

    #[test]
    fn a_role_needs_a_skill_that_counts() {
        assert_eq!(Weights::new(Skills::all(0)), None);
        assert!(
            Weights::new(Skills {
                game_sense: 1,
                ..Skills::all(0)
            })
            .is_some()
        );
    }

    #[test]
    fn a_text_has_words_for_the_usual_roles() {
        let words = |role: &str, language| super::role_words(&role.parse().unwrap(), language);
        for role in ["top", "jungle", "mid", "bot", "support"] {
            let role = format!("role:{role}");
            assert!(words(&role, "en").is_some() && words(&role, "pt").is_some());
            assert_eq!(words(&role, "ko"), words(&role, "en"));
        }
        assert_eq!(words("role:bot", "pt"), Some(["atirador", "atiradora"]));
        assert_eq!(words("role:bot", "en"), Some(["bot laner"; 2]));
        assert_eq!(words("role:coach", "pt"), None);
    }
}
