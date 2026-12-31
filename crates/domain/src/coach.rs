// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{About, Id, Kind, Name};

/// Marks the id of a coach's background.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BackgroundKind {}

impl Kind for BackgroundKind {
    const NAME: &'static str = "background";
}

/// Names a background, such as `background:analyst`.
pub type BackgroundId = Id<BackgroundKind>;

/// What a coach did before their first job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Background {
    /// What people call it.
    pub name: Name,
    /// What it means for a new coach.
    pub about: About,
}
