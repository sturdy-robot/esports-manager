// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/// How good a person is at one thing, from 1 to 99.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Skill(u8);

impl Skill {
    /// The lowest skill.
    pub const LEAST: u8 = 1;
    /// The highest skill.
    pub const MOST: u8 = 99;

    /// Makes a skill, or nothing if the number is outside the limits.
    #[must_use]
    pub fn new(value: i64) -> Option<Self> {
        let value = u8::try_from(value).ok()?;
        (Self::LEAST..=Self::MOST)
            .contains(&value)
            .then_some(Self(value))
    }
}

impl From<Skill> for u8 {
    fn from(skill: Skill) -> Self {
        skill.0
    }
}

impl From<Skill> for u32 {
    fn from(skill: Skill) -> Self {
        Self::from(skill.0)
    }
}

/// The skills that every genre uses, or one value for each of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneralSkills<T> {
    /// Playing well under pressure.
    pub mentality: T,
    /// Keeping attention through a long match.
    pub focus: T,
    /// Recovering after mistakes.
    pub tilt_resistance: T,
    /// Telling the team what matters, at the right time.
    pub communication: T,
}

impl<T: Copy> GeneralSkills<T> {
    /// Every value, always in the same order.
    #[must_use]
    pub fn values(&self) -> [T; 4] {
        [
            self.mentality,
            self.focus,
            self.tilt_resistance,
            self.communication,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::Skill;

    #[test]
    fn a_skill_goes_from_1_to_99() {
        assert_eq!(Skill::new(1).map(u32::from), Some(1));
        assert_eq!(Skill::new(99).map(u32::from), Some(99));
        assert_eq!(Skill::new(99).map(u8::from), Some(99));
        for wrong in [0, 100, -1, 257] {
            assert_eq!(Skill::new(wrong), None, "{wrong}");
        }
    }
}
