// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the news is made of: portals, scenes and stories.

mod choice;
mod fact;
mod story;
mod storyline;
mod template;

use std::collections::BTreeSet;

pub use choice::{Candidate, MatchFacts, Tone, has_satire, satire, scene_for, story_about};
pub use fact::{Situation, Stakes, TablePlace, TeamFact, TeamForm};
pub use story::{Headline, Paragraph, Story, StoryText};
pub use storyline::{
    BadStoryline, Fact, Fit, Size, Storyline, StorylineId, StorylineKind, Told, worth_telling,
};
pub use template::{Fill, Part, Template};

use crate::{Id, Kind, Name};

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

/// What can happen in a match. The rarest comes first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MatchEvent {
    /// The winner had a small chance.
    Upset,
    /// The winner has won several matches in a row.
    WinningStreak,
    /// The loser has lost several matches in a row.
    LosingStreak,
    /// The winner is first in the table now.
    Leader,
    /// The last possible game decided it.
    Close,
    /// The loser didn't win a game.
    Sweep,
    /// Someone won.
    Win,
}

impl MatchEvent {
    /// Every event, in order.
    pub const ALL: [Self; 7] = [
        Self::Upset,
        Self::WinningStreak,
        Self::LosingStreak,
        Self::Leader,
        Self::Close,
        Self::Sweep,
        Self::Win,
    ];
}

/// The drawing behind an article.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scene {
    /// It suits any news of a kind.
    Of(NewsKind),
    /// It is only for one thing that happens in a match.
    When(MatchEvent),
}

impl Scene {
    /// The kind of news it is for.
    #[must_use]
    pub const fn kind(self) -> NewsKind {
        match self {
            Self::Of(kind) => kind,
            Self::When(_) => NewsKind::Results,
        }
    }
}

/// What makes a story fit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Occasion {
    /// It is about a match.
    Match {
        /// What has to happen in it.
        event: MatchEvent,
        /// Whether it is hard on the loser.
        is_harsh: bool,
    },
    /// It is satire, and needs nothing to happen.
    Anytime,
}

impl Occasion {
    /// The kind of news it makes.
    #[must_use]
    pub const fn kind(self) -> NewsKind {
        match self {
            Self::Match { .. } => NewsKind::Results,
            Self::Anytime => NewsKind::Satire,
        }
    }

    /// What its texts can name.
    #[must_use]
    pub const fn fills(self) -> &'static [Fill] {
        const MATCH: &[Fill] = &[Fill::Winner, Fill::Loser, Fill::Score, Fill::League];
        match self {
            Self::Match {
                event: MatchEvent::WinningStreak | MatchEvent::LosingStreak,
                ..
            } => &Fill::ALL,
            Self::Match { .. } => MATCH,
            Self::Anytime => &[],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Fill, MatchEvent, NewsKind, Occasion, Scene};

    #[test]
    fn the_lists_have_their_order() {
        assert!(NewsKind::ALL.is_sorted());
        assert!(MatchEvent::ALL.is_sorted());
    }

    #[test]
    fn a_scene_knows_its_kind() {
        assert_eq!(Scene::Of(NewsKind::Satire).kind(), NewsKind::Satire);
        assert_eq!(Scene::When(MatchEvent::Upset).kind(), NewsKind::Results);
    }

    #[test]
    fn a_story_names_only_what_its_occasion_has() {
        let about = |event| Occasion::Match {
            event,
            is_harsh: false,
        };
        let has_streak = |event| about(event).fills().contains(&Fill::Streak);
        let with = MatchEvent::ALL
            .into_iter()
            .filter(|event| has_streak(*event));
        let streaks = [MatchEvent::WinningStreak, MatchEvent::LosingStreak];
        assert_eq!(with.collect::<Vec<_>>(), streaks);
        assert_eq!(about(MatchEvent::Win).fills().len(), 4);
        assert_eq!(about(MatchEvent::Win).kind(), NewsKind::Results);
        assert_eq!(Occasion::Anytime.fills(), []);
        assert_eq!(Occasion::Anytime.kind(), NewsKind::Satire);
    }
}
