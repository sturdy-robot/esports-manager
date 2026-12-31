// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use domain::{
    Background, BackgroundId, Id, Kind, Name, Region, RegionId, StartDates, Team, TeamId,
};

use crate::{Problem, Version};

/// Marks the id of a package.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PackageKind {}

impl Kind for PackageKind {
    const NAME: &'static str = "package";
}

/// Names a package, such as `package:base`.
pub type PackageId = Id<PackageKind>;

/// Who made a package, and what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageInfo {
    /// The name people see.
    pub title: Name,
    /// The version its author gave it.
    pub version: Version,
    /// Everyone who made it.
    pub authors: Vec<Name>,
    /// What others may do with it, as an SPDX name such as `CC-BY-4.0`.
    pub licence: Name,
}

/// Everything a new game starts from. Everything it points at exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct World {
    /// The packages it was made from, in order.
    pub packages: Vec<PackageInfo>,
    /// When a career can begin.
    pub start: StartDates,
    /// What the user's coach can have done before. There is at least one.
    pub backgrounds: BTreeMap<BackgroundId, Background>,
    /// Every region that a team can be in.
    pub regions: BTreeMap<RegionId, Region>,
    /// Every team.
    pub teams: BTreeMap<TeamId, Team>,
    /// The logos of the teams that have one.
    pub logos: BTreeMap<TeamId, Svg>,
    /// What belongs to the genre (ADR 0002).
    pub genre: GenreContent,
}

/// The text of an SVG picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Svg(pub String);

/// The content of one genre. A world has only one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenreContent {
    /// A multiplayer online battle arena.
    Moba(moba::Content),
}

/// Where a world comes from, such as folders on the disk.
pub trait WorldSource {
    /// Reads and checks the whole world.
    ///
    /// # Errors
    ///
    /// Returns every problem found. There is at least one.
    fn load(&self) -> Result<World, Vec<Problem>>;
}

/// What a world has, for someone who is checking it.
#[derive(Debug, PartialEq, Eq)]
pub struct WorldSummary {
    /// The packages it was made from, in order.
    pub packages: Vec<PackageInfo>,
    /// How many teams it has.
    pub teams: usize,
    /// How many players it has.
    pub players: usize,
}

/// Checks a world without starting a game.
///
/// # Errors
///
/// Returns every problem found. There is at least one.
pub fn validate(source: &impl WorldSource) -> Result<WorldSummary, Vec<Problem>> {
    let World {
        packages,
        start: _,
        backgrounds: _,
        regions: _,
        teams,
        logos: _,
        genre: GenreContent::Moba(moba),
    } = source.load()?;
    Ok(WorldSummary {
        packages,
        teams: teams.len(),
        players: moba.players.len(),
    })
}

#[cfg(test)]
impl World {
    /// A world with nothing in it, for a test to fill.
    pub(crate) fn empty() -> Self {
        let [season, roster] = ["2027-01-04", "2026-11-16"].map(|day| day.parse().unwrap());
        Self {
            packages: Vec::new(),
            start: StartDates::new(season, roster).unwrap(),
            backgrounds: BTreeMap::new(),
            regions: BTreeMap::new(),
            teams: BTreeMap::new(),
            logos: BTreeMap::new(),
            genre: GenreContent::Moba(moba::Content {
                roles: BTreeMap::new(),
                players: BTreeMap::new(),
            }),
        }
    }
}
