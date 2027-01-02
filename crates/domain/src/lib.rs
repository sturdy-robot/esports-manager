// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What every esport shares: people, calendar, teams and competitions.
//!
//! Pure Rust with no IO, and no word that belongs to one genre (ADR 0002).

mod chance;
mod coach;
mod colour;
mod count;
mod country;
mod days;
mod estimate;
mod grammar;
mod hash;
mod id;
mod keyed;
mod line;
mod locale;
mod mark;
mod mood;
mod morale;
mod news;
mod person;
mod personality;
mod season;
mod skill;
mod start;
mod talk;
mod taunt;
mod team;
mod tournament;
mod trust;
mod variation;

pub use chance::Chance;
pub use coach::{Background, BackgroundId, BackgroundKind, Coach, Effect, PictureId, PictureKind};
pub use colour::Colour;
pub use count::{BestOf, Count};
pub use country::Country;
pub use days::{days_before, days_later};
pub use estimate::Estimate;
pub use grammar::{Forms, WordGender, WordGenders, takes_an};
pub use hash::hash;
pub use id::{Id, Kind, NotAnId};
/// A day, with no time or time zone (ADR 0012).
pub use jiff::civil::Date;
/// A day of the week.
pub use jiff::civil::Weekday;
pub use keyed::{Key, Keyed, NotKeyed};
pub use line::{About, Line, Name};
pub use locale::Locale;
pub use mark::Mark;
pub use mood::Mood;
pub use morale::{Morale, MoraleStep};
pub use news::{
    AfterLoss, AfterWin, Available, AvailableQuote, BadFact, BadStoryline, BeforeMatch, Candidate,
    Draft, Excerpt, ExcerptId, ExcerptKind, Exchange, Fact, Fit, Form, Gap, Headline, Listed,
    NewsKind, Paragraph, Part, Party, Passage, Pick, Place, PlayerDay, PlayerFact, Portal,
    PortalId, PortalKind, Quote, QuoteId, QuoteKind, QuoteRule, RegionSide, Rule, Said, Scene,
    SceneId, SceneKind, Scoop, ShortQuote, Situation, Size, Speakers, Stakes, Story, StoryId,
    StoryKind, StoryText, Storyline, StorylineId, StorylineKind, Subject, TablePlace, Taunt,
    TauntDraft, TauntFact, TeamFact, TeamForm, Template, Theme, Told, Tone, Voice, Words,
    check_together, compose, compose_taunt, has_satire, is_same_kind, satire, scene_for,
    shared_language, who, worth_telling,
};
pub use person::{Language, LanguageLevel, Person, Pronouns};
pub use personality::{Description, Personality, Trait};
pub use season::{FIRST_SEASON, Seasons};
pub use skill::{GeneralSkills, Skill};
pub use start::StartDates;
pub use talk::{Approach, Day, Listener, Outcome, TALKS_A_DAY, Topic};
pub use taunt::{
    History, Meeting, QUIET_DAYS, Reaction, Rivalry, Stand, TARGET_REST, TAUNT_DAYS, TAUNT_REST,
    answers_taunt, someone_taunts, taunt_weight,
};
pub use team::{Region, RegionId, RegionKind, Tag, Team};
pub use tournament::{
    BadLink, BadStage, Bracket, BracketMatch, BracketPart, BracketState, Decision, Elsewhere,
    Entrants, Lead, Links, Match, MatchDay, Origin, Placed, Places, Play, Played, Pool, Round,
    RoundRobin, Score, Side, Span, Split, SplitPart, Stage, Stages, Standing, TeamList, Tournament,
    TournamentId, TournamentKind, Way, Weekdays, decide, decided_standings, standings,
};

pub use trust::{Trust, TrustStep};

/// Marks the id of a team.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TeamKind {}

impl Kind for TeamKind {
    const NAME: &'static str = "team";
}

/// Names a team, such as `team:jacare`.
pub type TeamId = Id<TeamKind>;

/// Marks the id of a player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PlayerKind {}

impl Kind for PlayerKind {
    const NAME: &'static str = "player";
}

/// Names a player, such as `player:pavio`.
pub type PlayerId = Id<PlayerKind>;
