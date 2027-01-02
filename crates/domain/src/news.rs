// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the news is made of: portals, scenes, storylines, excerpts and satire.

mod choice;
mod compose;
mod compose_taunt;
mod draft;
mod excerpt;
mod fact;
mod listed;
mod player_fact;
mod quote;
mod situation;
mod story;
mod storyline;
mod taunt_fact;
mod template;

use std::collections::BTreeSet;

pub use choice::{Candidate, Tone, has_satire, satire, scene_for};
pub use compose::{Scoop, compose, who};
pub use compose_taunt::{Exchange, TauntDraft, compose_taunt};
pub use draft::{Available, Draft, Passage, Words};
pub use excerpt::{
    Excerpt, ExcerptId, ExcerptKind, Place, RegionSide, Rule, Subject, shared_language,
};
pub use fact::TeamFact;
pub use listed::{BadFact, Fact, Form, Listed, Party, Theme, is_same_kind};
pub use player_fact::{BeforeMatch, PlayerDay, PlayerFact};
pub use quote::{
    AvailableQuote, Quote, QuoteId, QuoteKind, QuoteRule, Said, ShortQuote, Speakers, Voice,
};
pub use situation::{AfterLoss, AfterWin, Situation, Stakes, TablePlace, TeamForm};
pub use story::{Headline, Paragraph, Story, StoryText};
pub use storyline::{
    BadStoryline, Fit, Size, Storyline, StorylineId, StorylineKind, Told, check_together,
    worth_telling,
};
pub use taunt_fact::{Taunt, TauntFact};
pub use template::{Gap, Part, Pick, Template};

use crate::{Id, Kind, Name, RegionId};

/// Marks the id of a portal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PortalKind {}

impl Kind for PortalKind {
    const NAME: &'static str = "portal";
}

/// Names a portal, such as `portal:menos`.
pub type PortalId = Id<PortalKind>;

/// Marks the id of a scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SceneKind {}

impl Kind for SceneKind {
    const NAME: &'static str = "scene";
}

/// Names a scene, such as `scene:arena`.
pub type SceneId = Id<SceneKind>;

/// Marks the id of a story.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StoryKind {}

impl Kind for StoryKind {
    const NAME: &'static str = "story";
}

/// Names a story, such as `story:sweep_again`.
pub type StoryId = Id<StoryKind>;

/// A site that publishes news.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Portal {
    /// What people call it.
    pub name: Name,
    /// The kinds of news it writes.
    pub writes: BTreeSet<NewsKind>,
    /// Where its readers are. Without a region, they are everywhere.
    pub region: Option<RegionId>,
}

/// What a piece of news is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NewsKind {
    /// How a match ended.
    Results,
    /// Who joins and leaves a team.
    Transfers,
    /// What might happen.
    Rumours,
    /// What changed in the esport.
    Patches,
    /// Who was the best.
    Awards,
    /// What someone said.
    Interviews,
    /// Jokes that nobody should believe.
    Satire,
    /// Fans, streamers and the league itself.
    Community,
}

impl NewsKind {
    /// Every kind, in order.
    pub const ALL: [Self; 8] = [
        Self::Results,
        Self::Transfers,
        Self::Rumours,
        Self::Patches,
        Self::Awards,
        Self::Interviews,
        Self::Satire,
        Self::Community,
    ];
}

/// When a drawing suits an article.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scene<F> {
    /// The kind of news it is for.
    pub kind: NewsKind,
    /// The only facts it is for. Without any, it suits all news of the kind.
    pub when: Vec<F>,
}

#[cfg(test)]
mod tests {
    use super::NewsKind;

    #[test]
    fn the_list_of_kinds_has_its_order() {
        assert!(NewsKind::ALL.is_sorted());
    }
}
