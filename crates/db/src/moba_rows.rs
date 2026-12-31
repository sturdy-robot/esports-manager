// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rows that only a MOBA has (ADR 0002).

use diesel::prelude::*;
use diesel::sqlite::Sqlite;
use domain::{GeneralSkills, Name, Skill};
use moba::{Role, RoleId, Skills, Weights};

use crate::SaveError;
use crate::rows::{bad, id};
use crate::schema::{moba_players, moba_roles};

/// The part of a row that `skill_table!` adds in the schema.
macro_rules! skill_columns {
    ($row:ident, $table:ident) => {
        #[derive(Queryable, Selectable, Insertable)]
        #[diesel(table_name = $table, check_for_backend(Sqlite))]
        pub(crate) struct $row {
            mentality: i32,
            focus: i32,
            tilt_resistance: i32,
            communication: i32,
            laning: i32,
            farming: i32,
            reflexes: i32,
            accuracy: i32,
            kiting: i32,
            positioning: i32,
            improvisation: i32,
            support: i32,
            objective_control: i32,
            game_sense: i32,
        }

        impl $row {
            fn new<T: Copy>(skills: &Skills<T>, number: impl Fn(T) -> i32) -> Self {
                Self {
                    mentality: number(skills.general.mentality),
                    focus: number(skills.general.focus),
                    tilt_resistance: number(skills.general.tilt_resistance),
                    communication: number(skills.general.communication),
                    laning: number(skills.laning),
                    farming: number(skills.farming),
                    reflexes: number(skills.reflexes),
                    accuracy: number(skills.accuracy),
                    kiting: number(skills.kiting),
                    positioning: number(skills.positioning),
                    improvisation: number(skills.improvisation),
                    support: number(skills.support),
                    objective_control: number(skills.objective_control),
                    game_sense: number(skills.game_sense),
                }
            }

            fn read<T>(&self, value: impl Fn(i32) -> Option<T>) -> Option<Skills<T>> {
                Some(Skills {
                    general: GeneralSkills {
                        mentality: value(self.mentality)?,
                        focus: value(self.focus)?,
                        tilt_resistance: value(self.tilt_resistance)?,
                        communication: value(self.communication)?,
                    },
                    laning: value(self.laning)?,
                    farming: value(self.farming)?,
                    reflexes: value(self.reflexes)?,
                    accuracy: value(self.accuracy)?,
                    kiting: value(self.kiting)?,
                    positioning: value(self.positioning)?,
                    improvisation: value(self.improvisation)?,
                    support: value(self.support)?,
                    objective_control: value(self.objective_control)?,
                    game_sense: value(self.game_sense)?,
                })
            }
        }
    };
}

skill_columns!(SkillRow, moba_players);
skill_columns!(WeightRow, moba_roles);

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = moba_roles, check_for_backend(Sqlite))]
pub(crate) struct RoleRow {
    id: String,
    name: String,
    place: i32,
    #[diesel(embed)]
    weights: WeightRow,
}

impl RoleRow {
    pub(crate) fn new(id: &RoleId, role: &Role) -> Self {
        let Role {
            name,
            place,
            weights,
        } = role;
        Self {
            id: id.to_string(),
            name: name.to_string(),
            place: i32::from(*place),
            weights: WeightRow::new(weights.skills(), i32::from),
        }
    }

    pub(crate) fn read(&self) -> Result<(RoleId, Role), SaveError> {
        let of = &self.id;
        let weights = self.weights.read(|weight| u8::try_from(weight).ok());
        let role = Role {
            name: Name::new(&self.name).ok_or_else(|| bad(&self.name, "name", of))?,
            place: u8::try_from(self.place).map_err(|_| bad(&self.place, "place", of))?,
            weights: weights
                .and_then(Weights::new)
                .ok_or_else(|| bad("a number", "weight of a skill", of))?,
        };
        Ok((id(of, "id", of)?, role))
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = moba_players, check_for_backend(Sqlite))]
pub(crate) struct MobaPlayerRow {
    player: String,
    role: String,
    #[diesel(embed)]
    skills: SkillRow,
}

impl MobaPlayerRow {
    pub(crate) fn new(player: &str, role: &RoleId, skills: &Skills<Skill>) -> Self {
        Self {
            player: player.to_owned(),
            role: role.to_string(),
            skills: SkillRow::new(skills, |skill| i32::from(u8::from(skill))),
        }
    }

    pub(crate) fn read(&self) -> Result<(RoleId, Skills<Skill>), SaveError> {
        let of = &self.player;
        let skills = self.skills.read(|skill| Skill::new(i64::from(skill)));
        let skills = skills.ok_or_else(|| bad("a number", "skill", of))?;
        Ok((id(&self.role, "role", of)?, skills))
    }
}
