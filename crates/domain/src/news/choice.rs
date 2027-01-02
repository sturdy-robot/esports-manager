// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which satire and which scene come next.

use rand::{Rng, RngExt};

use super::listed::Fact;
use super::{NewsKind, Scene};

/// How the news treats the team that lost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// It is never harsh.
    Kind,
    /// Something harsh is like anything else.
    Any,
    /// It is harsh if it can be.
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

/// Chooses a satirical story, the one that was used longest ago.
pub fn satire<K>(
    stories: impl IntoIterator<Item = Candidate<K, ()>>,
    random: &mut impl Rng,
) -> Option<K> {
    let stories = stories.into_iter();
    first_by(stories.map(|story| ((), story.last_used, story.id)), random)
}

/// Chooses a scene for news of a kind that is about these facts. One that is only
/// for such facts comes first, and then the one that was used longest ago.
pub fn scene_for<'a, K, F: Fact + 'a>(
    scenes: impl IntoIterator<Item = Candidate<K, &'a Scene<F>>>,
    kind: NewsKind,
    about: &[F],
    random: &mut impl Rng,
) -> Option<K> {
    let fitting = scenes.into_iter().filter_map(|scene| {
        let Scene { kind: own, when } = scene.thing;
        let fits = when
            .iter()
            .all(|fact| about.iter().any(|one| one.is_like(fact)));
        (*own == kind && fits).then_some((when.is_empty(), scene.last_used, scene.id))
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
