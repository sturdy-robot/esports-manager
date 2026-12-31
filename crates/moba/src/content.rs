// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use domain::PlayerId;

use crate::{Player, Role, RoleId};

/// The part of a world that only a MOBA has. Every role a player has exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Content {
    /// The jobs in a line-up.
    pub roles: BTreeMap<RoleId, Role>,
    /// Every player, with or without a team.
    pub players: BTreeMap<PlayerId, Player>,
}
