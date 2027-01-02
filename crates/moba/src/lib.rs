// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The MOBA genre: roles, champions, draft and match engine (ADR 0002).
//!
//! Rules that vary between games or seasons are package data, not code.

mod content;
mod game;
mod game_fact;
mod player;
mod record;
mod role;
mod skills;
mod stand_in;
#[cfg(test)]
mod test_player;

pub use content::{Content, LineUp, Member};
pub use game::Strength;
pub use game_fact::{Figure, GameFact, Games};
pub use player::Player;
pub use record::{Attempt, BadCall, GameRecord, Lead, PlayerRecord, TeamRecord};
pub use role::{Role, RoleId, RoleKind, Weights, role_words};
pub use skills::Skills;
pub use stand_in::Series;
