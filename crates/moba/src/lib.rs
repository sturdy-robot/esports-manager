// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The MOBA genre: roles, champions, draft and match engine (ADR 0002).
//!
//! Rules that vary between games or seasons are package data, not code.

mod content;
mod game;
mod player;
mod role;
mod skills;

pub use content::{Content, LineUp, Member};
pub use game::first_wins;
pub use player::Player;
pub use role::{Role, RoleId, RoleKind, Weights};
pub use skills::Skills;
