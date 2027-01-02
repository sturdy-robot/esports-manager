// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How a portal puts an article together about a player who provokes a rival.

use std::collections::BTreeSet;

use rand::{Rng, RngExt};

use crate::{Description, Moment, PlayerId};

use super::compose::turns;
use super::draft::{Available, Passage, Words};
use super::excerpt::{ExcerptId, Place, Subject};
use super::listed::Fact;
use super::quote::{AvailableQuote, QuoteId, QuoteRule, Said, Voice};
use super::{Gap, PortalId};

/// What the news knows when a player, the talker, provokes a rival.
pub trait Exchange<F> {
    /// When it happens.
    fn moment(&self) -> Moment;

    /// Whether this is true.
    fn holds(&self, fact: &F) -> bool;

    /// Whether the game can fill in this gap, in a text about these facts.
    fn knows(&self, gap: Gap, facts: &[F]) -> bool;

    /// Which facts an article would rather talk about. A lower one comes first.
    fn rank(&self, fact: &F) -> u8;

    /// Who provokes the other one.
    fn talker(&self) -> &PlayerId;

    /// Who answers, if someone does.
    fn answers(&self) -> Option<&PlayerId>;

    /// Whether this describes a player.
    fn is(&self, player: &PlayerId, nature: Description) -> bool;
}

/// A piece of the article.
struct Chosen {
    passage: Passage,
    /// Whether it is about how often a team has won.
    is_run: bool,
}

/// An article about it, before the game fills it in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TauntDraft {
    /// Who writes it.
    pub portal: PortalId,
    /// Its title, its summary and its paragraphs.
    pub passages: Vec<Passage>,
}

/// Puts the article together, if a portal has words for it. Portals, excerpts and
/// quotes take turns.
pub fn compose_taunt<F: Fact>(
    Words { excerpts, quotes }: Words<'_, F>,
    exchange: &impl Exchange<F>,
    random: &mut impl Rng,
) -> Option<TauntDraft> {
    turns(excerpts, random).into_iter().find_map(|portal| {
        let own = excerpts.iter();
        let desk = Desk {
            own: own.filter(|(_, one)| one.rule.portal == *portal).collect(),
            quotes: quotes.iter().collect(),
            exchange,
        };
        let passages = desk.write(random)?;
        Some(TauntDraft {
            portal: portal.clone(),
            passages,
        })
    })
}

impl Moment {
    /// When a text about these facts fits. Without a fact about a win, that is before
    /// a match. So nobody reads that two teams are going to meet when they have just
    /// played.
    #[must_use]
    pub fn of<F: Fact>(facts: &[F]) -> Self {
        if facts.iter().any(Fact::is_after_win) {
            Self::AfterWin
        } else {
            Self::BeforeMatch
        }
    }
}

struct Desk<'a, F, E> {
    own: Vec<(&'a ExcerptId, &'a Available<F>)>,
    quotes: Vec<(&'a QuoteId, &'a AvailableQuote<F>)>,
    exchange: &'a E,
}

impl<F: Fact, E: Exchange<F>> Desk<'_, F, E> {
    fn write(&self, random: &mut impl Rng) -> Option<Vec<Passage>> {
        let title = self.excerpt(Place::TauntTitle, random)?;
        let summary = self.excerpt(Place::TauntSummary, random)?;
        let opening = self.excerpt(Place::Opening, random)?;
        // Either the player counts the wins of their team, or the portal does.
        let counts = random.random();
        let taunt = self.taunt(counts, random);
        let taunt = taunt.or_else(|| self.taunt(!counts, random))?;
        let record = if taunt.is_run {
            None
        } else {
            self.excerpt(Place::Record, random)
        };
        let answer = self.exchange.answers();
        let answer = answer.and_then(|player| {
            // Nobody admits something that the other one didn't say.
            let suits = |rule: &QuoteRule<F>| taunt.is_run || !is_run(&rule.when);
            self.says((player, Voice::Target), suits, |_| 0, random)
        });
        let (before, after) = match record {
            Some(record) if record.is_run => (Some(record), None),
            record => (None, record),
        };
        let first = [title, summary, opening].into_iter().chain(before);
        let all = first.chain([taunt]).chain(after).chain(answer);
        Some(all.map(|one| one.passage).collect())
    }

    /// An excerpt for this place.
    fn excerpt(&self, place: Place, random: &mut impl Rng) -> Option<Chosen> {
        let fitting = self.own.iter().filter_map(|(id, one)| {
            let facts = match &one.rule.subject {
                Subject::Any => &[],
                Subject::Facts(facts) => facts.as_slice(),
                Subject::Storyline(_) => return None,
            };
            let fits = one.rule.place == place
                && self.is_true(facts, &one.rule.unless)
                && self.knows(&one.gaps, facts);
            fits.then(|| ((self.rank(facts), one.last_used), (id, facts)))
        });
        let (id, facts) = pick(fitting, random)?;
        Some(Chosen {
            passage: Passage {
                excerpt: (*id).clone(),
                said: None,
                player: None,
            },
            is_run: is_run(facts),
        })
    }

    /// What the talker says, which counts the wins of their team or doesn't.
    fn taunt(&self, counts: bool, random: &mut impl Rng) -> Option<Chosen> {
        let talker = (self.exchange.talker(), Voice::Talker);
        let suits = |rule: &QuoteRule<F>| {
            let does_count = is_run(&rule.when);
            if counts { does_count } else { !does_count }
        };
        self.says(talker, suits, |facts| self.rank(facts), random)
    }

    /// What one of the two says, after words that introduce them.
    fn says(
        &self,
        (speaker, voice): (&PlayerId, Voice),
        suits: impl Fn(&QuoteRule<F>) -> bool,
        rank: impl Fn(&[F]) -> u8,
        random: &mut impl Rng,
    ) -> Option<Chosen> {
        let fitting = self.quotes.iter().filter_map(|(id, one)| {
            let rule = &one.rule;
            let has_nature = |nature| self.exchange.is(speaker, nature);
            let fits = rule.voice == voice
                && suits(rule)
                && rule.nature.is_none_or(has_nature)
                && self.is_true(&rule.when, &rule.unless)
                && self.knows(&one.gaps, &rule.when);
            fits.then(|| ((rank(&rule.when), one.last_used), (id, rule)))
        });
        let (id, rule) = pick(fitting, random)?;
        let place = if voice == Voice::Target {
            Place::TargetSays
        } else {
            Place::TalkerSays
        };
        let intro = self.excerpt(place, random)?;
        let said = Said {
            quote: (*id).clone(),
            speaker: speaker.clone(),
        };
        Some(Chosen {
            passage: Passage {
                said: Some(said),
                ..intro.passage
            },
            is_run: is_run(&rule.when),
        })
    }

    fn is_true(&self, facts: &[F], unless: &[F]) -> bool {
        Moment::of(facts) == self.exchange.moment()
            && facts.iter().all(|fact| self.exchange.holds(fact))
            && !unless.iter().any(|fact| self.exchange.holds(fact))
    }

    fn knows(&self, gaps: &BTreeSet<Gap>, facts: &[F]) -> bool {
        gaps.iter().all(|gap| self.exchange.knows(*gap, facts))
    }

    fn rank(&self, facts: &[F]) -> u8 {
        let ranks = facts.iter().map(|fact| self.exchange.rank(fact));
        ranks.min().unwrap_or(u8::MAX)
    }
}

/// Whether these are about how often a team has won.
fn is_run<F: Fact>(facts: &[F]) -> bool {
    facts.iter().any(|fact| fact.gaps().contains(&Gap::STREAK))
}

/// The one with the lowest key. Chance decides between those that are equal.
fn pick<K: Ord, T>(all: impl Iterator<Item = (K, T)>, random: &mut impl Rng) -> Option<T> {
    all.map(|(key, one)| ((key, random.random::<u64>()), one))
        .min_by(|(one, _), (other, _)| one.cmp(other))
        .map(|(_, one)| one)
}

#[cfg(test)]
mod tests;
