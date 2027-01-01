// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What happened in a match, and which story and scene fit it best.

use rand::{Rng, RngExt};

use crate::{BestOf, Chance};

use super::{MatchEvent, Occasion, Scene};

/// A win is an upset below this chance.
const UPSET: u32 = 350;

/// This many matches in a row are a streak.
const STREAK: u32 = 3;

/// What the news knows about a match that someone won.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchFacts {
    /// The chance that the winner had.
    pub chance: Chance,
    /// How long the match could be.
    pub best_of: BestOf,
    /// The games that the winner lost.
    pub lost_games: u8,
    /// How many matches in a row the winner has won, with this one.
    pub winner_streak: u32,
    /// How many matches in a row the loser has lost, with this one.
    pub loser_streak: u32,
    /// Whether the winner is first in the table now.
    pub is_leader: bool,
}

impl MatchFacts {
    /// Whether this happened in the match.
    #[must_use]
    pub fn has(&self, event: MatchEvent) -> bool {
        // In a match of one game, every win would be both.
        let is_long = self.best_of.games() > 1;
        match event {
            MatchEvent::Upset => self.chance < Chance::out_of_1000(UPSET),
            MatchEvent::WinningStreak => self.winner_streak >= STREAK,
            MatchEvent::LosingStreak => self.loser_streak >= STREAK,
            MatchEvent::Leader => self.is_leader,
            MatchEvent::Close => is_long && self.lost_games == self.best_of.games() / 2,
            MatchEvent::Sweep => is_long && self.lost_games == 0,
            MatchEvent::Win => true,
        }
    }

    /// How long the streak of a story is, if it is about one.
    #[must_use]
    pub const fn streak(&self, event: MatchEvent) -> Option<u32> {
        match event {
            MatchEvent::WinningStreak => Some(self.winner_streak),
            MatchEvent::LosingStreak => Some(self.loser_streak),
            MatchEvent::Upset
            | MatchEvent::Leader
            | MatchEvent::Close
            | MatchEvent::Sweep
            | MatchEvent::Win => None,
        }
    }
}

/// How the news treats the team that lost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// It never tells a harsh story.
    Kind,
    /// A harsh story is like any other.
    Any,
    /// It tells a harsh one if it can.
    Harsh,
}

/// Something to choose, and when it was chosen last. A higher number is later.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Candidate<K, T> {
    /// Its id.
    pub id: K,
    /// What it is.
    pub thing: T,
    /// Nothing means never.
    pub last_used: Option<u32>,
}

/// Chooses a story about a match. Of those about the rarest thing that happened,
/// it takes the one that was used longest ago.
pub fn story_about<K>(
    stories: impl IntoIterator<Item = Candidate<K, Occasion>>,
    facts: &MatchFacts,
    tone: Tone,
    random: &mut impl Rng,
) -> Option<(K, MatchEvent)> {
    let fitting = stories.into_iter().filter_map(|story| {
        let Candidate {
            id,
            thing: Occasion::Match { event, is_harsh },
            last_used,
        } = story
        else {
            return None;
        };
        let suits = match tone {
            Tone::Kind => !is_harsh,
            Tone::Any | Tone::Harsh => true,
        };
        let is_wanted = tone == Tone::Harsh && is_harsh;
        (suits && facts.has(event)).then_some(((!is_wanted, event), last_used, (id, event)))
    });
    first_by(fitting, random)
}

/// Chooses a satirical story, the one that was used longest ago.
pub fn satire<K>(
    stories: impl IntoIterator<Item = Candidate<K, Occasion>>,
    random: &mut impl Rng,
) -> Option<K> {
    let satire = stories
        .into_iter()
        .filter(|story| story.thing == Occasion::Anytime)
        .map(|story| ((), story.last_used, story.id));
    first_by(satire, random)
}

/// Chooses a scene for a story. One that is only for its event comes before the
/// others, and then the one that was used longest ago.
pub fn scene_for<K>(
    scenes: impl IntoIterator<Item = Candidate<K, Scene>>,
    story: Occasion,
    random: &mut impl Rng,
) -> Option<K> {
    let fitting = scenes.into_iter().filter_map(|scene| {
        let rank = match (scene.thing, story) {
            (Scene::When(only), Occasion::Match { event, .. }) if only == event => 0,
            (Scene::Of(kind), _) if kind == story.kind() => 1,
            (Scene::When(_) | Scene::Of(_), _) => return None,
        };
        Some((rank, scene.last_used, scene.id))
    });
    first_by(fitting, random)
}

/// The thing with the lowest rank that was used longest ago. Chance decides
/// between those that are equal, so each career has its own news.
fn first_by<R: Ord, T>(
    things: impl Iterator<Item = (R, Option<u32>, T)>,
    random: &mut impl Rng,
) -> Option<T> {
    let things =
        things.map(|(rank, last_used, thing)| ((rank, last_used, random.random::<u64>()), thing));
    things
        .min_by(|(one, _), (other, _)| one.cmp(other))
        .map(|(_, thing)| thing)
}

/// Every seventh day has satire, more or less.
#[must_use]
pub fn has_satire(random: &mut impl Rng) -> bool {
    random.random_ratio(1, 7)
}

#[cfg(test)]
mod tests;
