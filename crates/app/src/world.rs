// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use domain::{
    Background, BackgroundId, Excerpt, ExcerptId, Id, Kind, Name, Personality, PlayerId, Portal,
    PortalId, Quote, QuoteId, Region, RegionId, Scene, SceneId, StartDates, Story, StoryId,
    Storyline, StorylineId, Team, TeamId, Tournament, TournamentId,
};

use crate::{Image, NewsFact, Problem, Version};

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
    /// Its id, which stays the same in every version.
    pub id: PackageId,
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
    /// Every league and event.
    pub tournaments: BTreeMap<TournamentId, Tournament>,
    /// The logos of the tournaments that have one.
    pub tournament_logos: BTreeMap<TournamentId, Svg>,
    /// The pictures of the players that have one.
    pub pictures: BTreeMap<PlayerId, Image>,
    /// What the players are like of whom a package says it.
    pub personalities: BTreeMap<PlayerId, Personality>,
    /// What the news is made of.
    pub news: News,
    /// What belongs to the genre (ADR 0002).
    pub genre: GenreContent,
}

/// What the news is made of. A world can have none.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct News {
    /// Every site.
    pub portals: BTreeMap<PortalId, Portal>,
    /// The logos of the portals that have one.
    pub portal_logos: BTreeMap<PortalId, Svg>,
    /// What each drawing is for, and the drawing. It has the two colours as
    /// `var(--a)` and `var(--b)`.
    pub scenes: BTreeMap<SceneId, (Scene<NewsFact>, Svg)>,
    /// What makes a match worth telling.
    pub storylines: BTreeMap<StorylineId, Storyline<NewsFact>>,
    /// What articles about matches are made of. The portal of each one is there and
    /// writes about results, and so is its storyline. Each of those portals can
    /// write about any match.
    pub excerpts: BTreeMap<ExcerptId, Excerpt<NewsFact>>,
    /// What people can say about a match.
    pub quotes: BTreeMap<QuoteId, Quote<NewsFact>>,
    /// Every satirical story. Its portal is there and writes satire.
    pub stories: BTreeMap<StoryId, Story>,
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
    /// How many tournaments it has.
    pub tournaments: usize,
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
        tournaments,
        tournament_logos: _,
        pictures: _,
        personalities: _,
        news: _,
        genre: GenreContent::Moba(moba),
    } = source.load()?;
    Ok(WorldSummary {
        packages,
        teams: teams.len(),
        tournaments: tournaments.len(),
        players: moba.players.len(),
    })
}
