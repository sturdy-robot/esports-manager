// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How a portal puts an article about a match together.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use rand::{Rng, RngExt};

use crate::PlayerId;

use super::excerpt::{ExcerptId, Place, RegionSide, Rule, Subject};
use super::listed::{Fact, Theme};
use super::{Gap, PortalId, StorylineId, Tone};

/// The most paragraphs after the one with the result.
const MOST_DETAILS: usize = 3;

/// What the news knows about one match.
pub trait Scoop<F> {
    /// Everyone who played. The one that an article would rather talk about comes
    /// first.
    fn players(&self) -> &[PlayerId];

    /// Whether this is true, about this player if the fact is about one.
    fn holds(&self, fact: &F, player: Option<&PlayerId>) -> bool;

    /// Whether the game can fill in this gap, in a text about these facts and this
    /// player.
    fn knows(&self, gap: Gap, facts: &[F], player: Option<&PlayerId>) -> bool;

    /// The side that a portal takes.
    fn side(&self, portal: &PortalId) -> Option<RegionSide>;
}

/// An excerpt that a portal can use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Available<F> {
    /// When it fits.
    pub rule: Rule<F>,
    /// What the game has to fill in, in any of its languages.
    pub gaps: BTreeSet<Gap>,
    /// The number of the last article that had it. Nothing means never.
    pub last_used: Option<u32>,
}

/// An article about a match, before the game fills it in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft<F> {
    /// Who writes it.
    pub portal: PortalId,
    /// The storyline that it is about, by its place in the list.
    pub lead: Option<usize>,
    /// What its title is about.
    pub about: Vec<F>,
    /// Its title, its summary and its paragraphs, and the player that each one is
    /// about.
    pub excerpts: Vec<(ExcerptId, Option<PlayerId>)>,
}

/// Finds who these facts are true for. Without one about a player, that is nobody.
/// The players in `told` already had a paragraph.
pub fn who<F: Fact>(
    facts: &[F],
    scoop: &impl Scoop<F>,
    told: &BTreeSet<PlayerId>,
) -> Option<Option<PlayerId>> {
    let all = |player: Option<&PlayerId>| facts.iter().all(|fact| scoop.holds(fact, player));
    if !facts.iter().any(|fact| fact.theme() == Theme::Player) {
        return all(None).then_some(None);
    }
    let mut players = scoop.players().iter();
    players
        .find(|player| !told.contains(player) && all(Some(player)))
        .map(|player| Some(player.clone()))
}

/// Puts an article together. `storylines` are the ones worth telling, with their
/// facts, and the first one leads.
///
/// Portals take turns, and so do the excerpts that fit equally well.
pub fn compose<F: Fact>(
    excerpts: &BTreeMap<ExcerptId, Available<F>>,
    storylines: &[(StorylineId, Vec<F>)],
    scoop: &impl Scoop<F>,
    tone: Tone,
    random: &mut impl Rng,
) -> Option<Draft<F>> {
    let mut portals: BTreeMap<&PortalId, Option<u32>> = BTreeMap::new();
    for one in excerpts.values() {
        let last = portals.entry(&one.rule.portal).or_default();
        *last = (*last).max(one.last_used);
    }
    let mut turns: Vec<_> = portals
        .into_iter()
        .map(|(portal, last)| ((last, random.random::<u64>()), portal))
        .collect();
    turns.sort_unstable();
    turns.into_iter().find_map(|(_, portal)| {
        let desk = Desk {
            own: excerpts
                .iter()
                .filter(|(_, one)| one.rule.portal == *portal)
                .collect(),
            storylines,
            scoop,
            side: scoop.side(portal),
            tone,
        };
        desk.write(portal, random)
    })
}

/// One portal that writes about one match.
struct Desk<'a, F, S> {
    own: Vec<(&'a ExcerptId, &'a Available<F>)>,
    storylines: &'a [(StorylineId, Vec<F>)],
    scoop: &'a S,
    side: Option<RegionSide>,
    tone: Tone,
}

/// What an article has told so far.
struct Told<F> {
    facts: Vec<F>,
    players: BTreeSet<PlayerId>,
}

/// An excerpt that fits, and what it would tell.
struct Fitting<'a, F> {
    id: &'a ExcerptId,
    one: &'a Available<F>,
    /// The storyline that it tells, by its place in the list.
    storyline: Option<usize>,
    facts: &'a [F],
    player: Option<PlayerId>,
}

impl<F: Fact> Told<F> {
    const fn nothing() -> Self {
        Self {
            facts: Vec::new(),
            players: BTreeSet::new(),
        }
    }

    fn has(&self, facts: &[F]) -> bool {
        facts
            .iter()
            .any(|fact| self.facts.iter().any(|told| told.is_like(fact)))
    }

    fn add(&mut self, one: &Fitting<'_, F>) {
        self.facts.extend(one.facts);
        self.players.extend(one.player.clone());
    }
}

impl<'a, F: Fact, S: Scoop<F>> Desk<'a, F, S> {
    fn write(&self, portal: &PortalId, random: &mut impl Rng) -> Option<Draft<F>> {
        let lead = self.lead();
        let mut headline = Told::nothing();
        let title = self.best(Place::Title, lead, &headline, random)?;
        headline.add(&title);
        // The summary doesn't say the same as the title.
        let summary = self.best(Place::Summary, lead, &headline, random)?;
        let mut told = Told::nothing();
        let result = self.best(Place::Result, lead, &told, random)?;
        told.add(&result);
        let mut details = Vec::new();
        while details.len() < MOST_DETAILS {
            let Some(detail) = self.detail(lead, &told, random) else {
                break;
            };
            told.add(&detail);
            details.push(detail);
        }
        let about = if lead.is_some() {
            self.facts_of(lead)
        } else {
            title.facts
        };
        details.sort_by_key(|detail| order(detail, lead));
        let all = [title, summary, result].into_iter().chain(details);
        Some(Draft {
            portal: portal.clone(),
            lead,
            about: about.to_vec(),
            excerpts: all.map(|one| (one.id.clone(), one.player)).collect(),
        })
    }

    /// The first storyline that this portal can write about.
    fn lead(&self) -> Option<usize> {
        let told = Told::nothing();
        let places = [Place::Title, Place::Result, Place::Detail];
        let can_tell = places
            .into_iter()
            .flat_map(|place| self.fitting(place, &told))
            .filter_map(|one| one.storyline);
        can_tell.min()
    }

    /// The best one for a place that has a single excerpt. One about the lead comes
    /// first. In an article with a lead, any other one is equal.
    fn best(
        &self,
        place: Place,
        lead: Option<usize>,
        told: &Told<F>,
        random: &mut impl Rng,
    ) -> Option<Fitting<'a, F>> {
        let lead_facts = self.facts_of(lead);
        let rank = |one: &Fitting<'a, F>| {
            let is_about = |fact: &F| lead_facts.iter().any(|lead| lead.is_like(fact));
            if one.storyline.is_some() {
                // Another storyline never takes the first places.
                (one.storyline == lead).then_some(0)
            } else if !one.facts.is_empty() && one.facts.iter().all(is_about) {
                Some(1)
            } else {
                Some(2)
            }
        };
        self.first_by(self.fitting(place, told), rank, random)
    }

    fn detail(
        &self,
        lead: Option<usize>,
        told: &Told<F>,
        random: &mut impl Rng,
    ) -> Option<Fitting<'a, F>> {
        let rank = |one: &Fitting<'a, F>| Some(order(one, lead));
        self.first_by(self.fitting(Place::Detail, told), rank, random)
    }

    /// The one with the lowest rank that was used longest ago. Chance decides
    /// between those that are equal.
    fn first_by<R: Ord>(
        &self,
        all: impl Iterator<Item = Fitting<'a, F>>,
        rank: impl Fn(&Fitting<'a, F>) -> Option<R>,
        random: &mut impl Rng,
    ) -> Option<Fitting<'a, F>> {
        let wants_harsh = self.tone == Tone::Harsh;
        all.filter_map(|one| {
            let is_wanted = wants_harsh && one.one.rule.is_harsh;
            let rank = (Reverse(is_wanted), rank(&one)?, one.one.last_used);
            Some(((rank, random.random::<u64>()), one))
        })
        .min_by(|(one, _), (other, _)| one.cmp(other))
        .map(|(_, one)| one)
    }

    /// Every excerpt for this place that is true and tells nothing twice.
    fn fitting(&self, place: Place, told: &Told<F>) -> impl Iterator<Item = Fitting<'a, F>> {
        self.own.iter().filter_map(move |&(id, one)| {
            let Rule {
                subject,
                unless,
                side,
                is_harsh,
                ..
            } = &one.rule;
            let storyline = match subject {
                Subject::Storyline(of) => {
                    let mut known = self.storylines.iter();
                    Some(known.position(|(id, _)| id == of)?)
                }
                Subject::Any | Subject::Facts(_) => None,
            };
            let facts = match subject {
                Subject::Any => &[],
                Subject::Facts(facts) => facts.as_slice(),
                Subject::Storyline(_) => self.facts_of(storyline),
            };
            let suits = one.rule.place == place
                && !(*is_harsh && self.tone == Tone::Kind)
                && side.is_none_or(|side| self.side == Some(side))
                && !told.has(facts);
            if !suits {
                return None;
            }
            let player = who(facts, self.scoop, &told.players)?;
            let of = player.as_ref();
            let fits = !unless.iter().any(|fact| self.scoop.holds(fact, of))
                && one.gaps.iter().all(|gap| self.scoop.knows(*gap, facts, of));
            fits.then_some(Fitting {
                id,
                one,
                storyline,
                facts,
                player,
            })
        })
    }

    fn facts_of(&self, storyline: Option<usize>) -> &'a [F] {
        let storyline = storyline.and_then(|place| self.storylines.get(place));
        storyline.map_or(&[], |(_, facts)| facts)
    }
}

/// Where a paragraph goes after the result: the lead, the other storylines, how
/// players did, the match, and the table.
fn order<F: Fact>(one: &Fitting<'_, F>, lead: Option<usize>) -> (bool, bool, Option<Theme>) {
    let is_other = one.storyline != lead || lead.is_none();
    let theme = one.facts.iter().map(Fact::theme).max();
    (is_other, one.storyline.is_none(), theme)
}

#[cfg(test)]
mod tests;
