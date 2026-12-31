// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;

use crate::{About, Country, Id, Kind, Name, Pronouns};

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
    /// What it changes in a career.
    pub effects: BTreeSet<Effect>,
}

/// Something small that a background changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Effect {
    /// The OVR ranges of other teams are narrow, as in [`crate::Estimate::close`].
    CloseRivalRanges,
}

/// Marks the id of a picture that comes with the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PictureKind {}

impl Kind for PictureKind {
    const NAME: &'static str = "picture";
}

/// Names a picture, such as `picture:coach_1`.
pub type PictureId = Id<PictureKind>;

/// The person that the user plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coach {
    /// What everyone calls them.
    pub name: Name,
    /// How people refer to them.
    pub pronouns: Pronouns,
    /// The country they are from.
    pub country: Country,
    /// Their face.
    pub picture: PictureId,
    /// What they did before.
    pub background: BackgroundId,
}
