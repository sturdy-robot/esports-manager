// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{Person, Skill, TeamId};

use crate::{RoleId, Skills};

/// A professional player of a MOBA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    /// Who they are.
    pub person: Person,
    /// Their team. A free agent has none.
    pub team: Option<TeamId>,
    /// The role they play.
    pub role: RoleId,
    /// What they are good at.
    pub skills: Skills<Skill>,
}
