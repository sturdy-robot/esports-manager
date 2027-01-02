// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How a portal puts an article about a match together.

mod quotes;

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use rand::{Rng, RngExt};

use crate::PlayerId;

use super::draft::{Available, Draft, Passage, Words};
use super::excerpt::{ExcerptId, Place, RegionSide, Rule, Subject};
use super::listed::{Fact, Theme};
use super::quote::{AvailableQuote, QuoteId, Speakers};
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
    words: Words<'_, F>,
    storylines: &[(StorylineId, Vec<F>)],
    scoop: &(impl Scoop<F> + Speakers),
    tone: Tone,
    random: &mut impl Rng,
) -> Option<Draft<F>> {
    let Words { excerpts, quotes } = words;
    turns(excerpts, random).into_iter().find_map(|portal| {
        let desk = Desk {
            own: excerpts
                .iter()
                .filter(|(_, one)| one.rule.portal == *portal)
                .collect(),
            quotes,
            storylines,
            scoop,
            side: scoop.side(portal),
            tone,
        };
        desk.write(portal, random)
    })
}

/// Every portal. The one that wrote longest ago comes first.
pub(super) fn turns<'a, F>(
    excerpts: &'a BTreeMap<ExcerptId, Available<F>>,
    random: &mut impl Rng,
) -> Vec<&'a PortalId> {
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
    turns.into_iter().map(|(_, portal)| portal).collect()
}

/// One portal that writes about one match.
struct Desk<'a, F, S> {
    own: Vec<(&'a ExcerptId, &'a Available<F>)>,
    quotes: &'a BTreeMap<QuoteId, AvailableQuote<F>>,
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

impl<'a, F: Fact, S: Scoop<F> + Speakers> Desk<'a, F, S> {
    fn write(&self, portal: &PortalId, random: &mut impl Rng) -> Option<Draft<F>> {
        let lead = self.lead();
        let mut headline = Told::nothing();
        let title = self.best(Place::Title, lead, &headline, random)?;
        headline.add(&title);
        let summary = self.summary(lead, &headline, random)?;
        let mut told = Told::nothing();
        if summary.storyline.is_none() {
            told.add(&summary);
        }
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
        let mut all = vec![title, summary, result];
        all.append(&mut details);
        let names_next =
            |one: &Fitting<'_, F>| Gap::NEXT.iter().any(|gap| one.one.gaps.contains(gap));
        let next = if all.iter().any(names_next) {
            None
        } else {
            self.best(Place::Next, lead, &told, random)
        };
        let quote = self.quote(about, random);
        let passages = all.into_iter().map(Passage::from).chain(quote);
        Some(Draft {
            portal: portal.clone(),
            lead,
            about: about.to_vec(),
            passages: passages.chain(next.map(Passage::from)).collect(),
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
                return (one.storyline == lead).then_some(0);
            }
            if self.is_wanted(one) {
                Some(1)
            } else if !one.facts.is_empty() && one.facts.iter().all(is_about) {
                Some(2)
            } else {
                Some(3)
            }
        };
        first_by(self.fitting(place, told), rank, random)
    }

    /// One that tells something new, or more about the lead. One that fits any match
    /// is the last choice.
    fn summary(
        &self,
        lead: Option<usize>,
        headline: &Told<F>,
        random: &mut impl Rng,
    ) -> Option<Fitting<'a, F>> {
        let says_more = |one: &Fitting<'a, F>| {
            let is_wanted = self.is_wanted(one);
            let is_new = one.storyline.is_none() && (is_wanted || !one.facts.is_empty());
            is_new.then_some(Reverse(is_wanted))
        };
        let of_lead = |one: &Fitting<'a, F>| (one.storyline == lead).then_some(());
        if lead.is_some() {
            let new = self.fitting(Place::Summary, headline);
            if let Some(new) = first_by(new, says_more, random) {
                return Some(new);
            }
            let nothing = Told::nothing();
            let more = self.fitting(Place::Summary, &nothing);
            if let Some(more) = first_by(more, of_lead, random) {
                return Some(more);
            }
        }
        self.best(Place::Summary, lead, headline, random)
    }

    fn detail(
        &self,
        lead: Option<usize>,
        told: &Told<F>,
        random: &mut impl Rng,
    ) -> Option<Fitting<'a, F>> {
        let rank = |one: &Fitting<'a, F>| {
            // What someone said before the match is what readers wait for.
            let is_about_words = one.facts.iter().any(Fact::is_about_words);
            let first = (Reverse(is_about_words), Reverse(self.is_wanted(one)));
            Some((is_other(one, lead), first, order(one, lead)))
        };
        first_by(self.fitting(Place::Detail, told), rank, random)
    }

    /// Whether it is harsh, for a user who gets harsh news.
    fn is_wanted(&self, one: &Fitting<'a, F>) -> bool {
        self.tone == Tone::Harsh && one.one.rule.is_harsh
    }

    /// Every excerpt for this place that is true and tells nothing twice.
    fn fitting(&self, place: Place, told: &Told<F>) -> impl Iterator<Item = Fitting<'a, F>> {
        self.fitting_with(place, told, |gap, facts, of| {
            self.scoop.knows(gap, facts, of)
        })
    }

    /// The same, when something else says what the game can fill in.
    fn fitting_with(
        &self,
        place: Place,
        told: &Told<F>,
        can_fill: impl Fn(Gap, &[F], Option<&PlayerId>) -> bool,
    ) -> impl Iterator<Item = Fitting<'a, F>> {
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
            // What someone said before the match isn't how they played in it.
            let is_about_words = facts.iter().any(Fact::is_about_words);
            let nobody = BTreeSet::new();
            let told = if is_about_words {
                &nobody
            } else {
                &told.players
            };
            let player = who(facts, self.scoop, told)?;
            let of = player.as_ref();
            let fits = !unless.iter().any(|fact| self.scoop.holds(fact, of))
                && one.gaps.iter().all(|gap| can_fill(*gap, facts, of));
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

impl<F> From<Fitting<'_, F>> for Passage {
    fn from(one: Fitting<'_, F>) -> Self {
        Self {
            excerpt: one.id.clone(),
            said: None,
            player: one.player,
        }
    }
}

/// The one with the lowest rank that was used longest ago. Chance decides
/// between those that are equal.
fn first_by<'a, F, R: Ord>(
    all: impl Iterator<Item = Fitting<'a, F>>,
    rank: impl Fn(&Fitting<'a, F>) -> Option<R>,
    random: &mut impl Rng,
) -> Option<Fitting<'a, F>> {
    all.filter_map(|one| {
        let rank = (rank(&one)?, one.one.last_used);
        Some(((rank, random.random::<u64>()), one))
    })
    .min_by(|(one, _), (other, _)| one.cmp(other))
    .map(|(_, one)| one)
}

fn is_other<F>(one: &Fitting<'_, F>, lead: Option<usize>) -> bool {
    one.storyline != lead
}

/// Where a paragraph goes after the result: the lead, the other storylines, how
/// players did, the match, and the table.
fn order<F: Fact>(one: &Fitting<'_, F>, lead: Option<usize>) -> (bool, bool, Option<Theme>) {
    let theme = one.facts.iter().map(Fact::theme).max();
    (is_other(one, lead), one.storyline.is_none(), theme)
}

#[cfg(test)]
mod tests;
