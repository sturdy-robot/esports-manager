// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Use cases, the ports they need, and the views that screens show.
//!
//! The desktop app and the CLI call this crate and add no rules (ADR 0001).

mod about;
mod problem;
mod version;
mod world;

pub use about::{About, about};
pub use problem::{Grammar, Place, Problem, Reason, Rule, ValueType};
pub use version::{NotAVersion, Version};
pub use world::{
    GenreContent, PackageId, PackageInfo, PackageKind, World, WorldSource, WorldSummary, validate,
};
