// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Use cases, the ports they need, and the views that screens show.
//!
//! The desktop app and the CLI call this crate and add no rules (ADR 0001).

mod about;

pub use about::{About, about};
