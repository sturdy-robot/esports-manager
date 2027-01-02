// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{Estimate, GeneralSkills, Skill};
use moba::{Member, Skills};
use serde::Serialize;
use specta::Type;

use crate::OvrRange;

/// A skill of a player, and how much it matters in their role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
pub struct SkillLine {
    /// Which one it is.
    pub skill: SkillName,
    /// How good they are at it.
    pub rating: Rating,
    /// How much it counts in the OVR of their role.
    pub counts: Importance,
}

/// A number from 1 to 99, as the user knows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Rating {
    /// It belongs to the user's own player.
    Exact(u32),
    /// It can be any of these.
    Range(OvrRange),
}

/// How much a skill counts in the OVR of a role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum Importance {
    /// Nearly as much as the one that counts the most.
    High,
    /// About half as much.
    Medium,
    /// Less than that.
    Low,
    /// Not at all.
    None,
}

/// Every skill of a MOBA player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum SkillName {
    /// Playing well under pressure.
    Mentality,
    /// Keeping attention through a long match.
    Focus,
    /// Recovering after mistakes.
    TiltResistance,
    /// Telling the team what matters.
    Communication,
    /// Winning the first minutes.
    Laning,
    /// Collecting gold.
    Farming,
    /// Reacting in time.
    Reflexes,
    /// Hitting abilities that can miss.
    Accuracy,
    /// Attacking while moving away.
    Kiting,
    /// Standing in the right place in a fight.
    Positioning,
    /// Finding a way when the plan fails.
    Improvisation,
    /// Helping others do their part.
    Support,
    /// Taking dragons, towers and other objectives.
    ObjectiveControl,
    /// Knowing what will happen next.
    GameSense,
}

/// The name of each skill, in the place of its value.
const NAMES: Skills<SkillName> = Skills {
    general: GeneralSkills {
        mentality: SkillName::Mentality,
        focus: SkillName::Focus,
        tilt_resistance: SkillName::TiltResistance,
        communication: SkillName::Communication,
    },
    laning: SkillName::Laning,
    farming: SkillName::Farming,
    reflexes: SkillName::Reflexes,
    accuracy: SkillName::Accuracy,
    kiting: SkillName::Kiting,
    positioning: SkillName::Positioning,
    improvisation: SkillName::Improvisation,
    support: SkillName::Support,
    objective_control: SkillName::ObjectiveControl,
    game_sense: SkillName::GameSense,
};

impl Rating {
    /// The highest that it can be.
    pub(super) const fn most(self) -> u32 {
        match self {
            Self::Exact(number) => number,
            Self::Range(range) => range.most,
        }
    }
}

impl Importance {
    /// Compares a weight with the highest one of the same role, in thirds.
    fn new(weight: u8, highest: u8) -> Self {
        let (weight, highest) = (u32::from(weight) * 3, u32::from(highest));
        if weight == 0 {
            Self::None
        } else if weight <= highest {
            Self::Low
        } else if weight <= highest * 2 {
            Self::Medium
        } else {
            Self::High
        }
    }
}

/// The general skills, and then those of a MOBA.
pub(super) fn lines(member: &Member<'_>, is_own: bool) -> (Vec<SkillLine>, Vec<SkillLine>) {
    let weights = member.role.weights.skills();
    let highest = weights.values().max().unwrap_or(0);
    let skills = member.player.skills.values().zip(weights.values());
    let line = |(skill, (value, weight)): (SkillName, (Skill, u8))| SkillLine {
        skill,
        rating: if is_own {
            Rating::Exact(value.into())
        } else {
            let whose = format!("{skill:?} {}", member.id);
            Rating::Range(Estimate::first(value.into(), &whose).into())
        },
        counts: Importance::new(weight, highest),
    };
    let mut general: Vec<SkillLine> = NAMES.values().zip(skills).map(line).collect();
    let moba = general.split_off(NAMES.general.values().len());
    (general, moba)
}
