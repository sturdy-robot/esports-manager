// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The MOBA genre: roles, champions, draft and match engine (ADR 0002).
//!
//! Rules that vary between games or seasons are package data, not code.

mod content;
mod player;
mod role;
mod skills;

pub use content::Content;
pub use player::Player;
pub use role::{Role, RoleId, RoleKind, Weights};
pub use skills::Skills;
