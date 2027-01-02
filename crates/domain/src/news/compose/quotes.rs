// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Who an article quotes, and what they say.

use rand::{Rng, RngExt};

use crate::{PlayerId, Voice};

use super::super::excerpt::Place;
use super::super::listed::{Fact, Party};
use super::super::quote::{AvailableQuote, QuoteId, QuoteRule, Said, Speakers};
use super::{Desk, Gap, Passage, Scoop, Told, first_by, who};

/// A quote that fits, and who it is about.
struct Sayable<'a, F> {
    id: &'a QuoteId,
    one: &'a AvailableQuote<F>,
    speakers: Vec<&'a PlayerId>,
    about: Option<PlayerId>,
}

impl<F: Fact> Sayable<'_, F> {
    fn is_about_words(&self) -> bool {
        self.one.rule.when.iter().any(Fact::is_about_words)
    }
}

impl<'a, F: Fact, S: Scoop<F> + Speakers> Desk<'a, F, S> {
    /// What someone said about the match, after words that introduce them. `about`
    /// is what the article is about. If it is about what someone said before the
    /// match, either of the two rivals can speak.
    pub(super) fn quote(&self, about: &[F], random: &mut impl Rng) -> Option<Passage> {
        let party = self.party_of(about);
        let is_about_words = about.iter().any(Fact::is_about_words);
        let is_about = |fact: &F| {
            let is_answer = is_about_words && fact.is_about_words();
            is_answer || about.iter().any(|told| told.is_like(fact))
        };
        let answers = |one: &Sayable<'_, F>| is_about_words && one.is_about_words();
        let Sayable {
            id,
            speakers,
            about: player,
            ..
        } = self
            .sayable()
            .filter(|one| self.speaks_for(one) == Some(party) || answers(one))
            .min_by_key(|one| {
                let when = &one.one.rule.when;
                let is_related = !when.is_empty() && when.iter().all(is_about);
                let rank = (!is_related, !one.is_about_words());
                (rank, one.one.last_used, random.random::<u64>())
            })?;
        let party = self.scoop.party(speakers.first()?)?;
        let speaker = speakers
            .into_iter()
            .min_by_key(|_| random.random::<u64>())?;
        let place = match party {
            Party::Winner => Place::WinnerSays,
            Party::Loser => Place::LoserSays,
        };
        let knows = |gap: Gap, facts: &[F], of: Option<&PlayerId>| {
            // Words that name the player introduce someone else.
            let about_other = || player.as_ref().is_some_and(|player| player != speaker);
            match gap {
                Gap::SPEAKER => true,
                Gap::SPEAKER_ROLE => self.scoop.knows(Gap::ROLE, facts, Some(speaker)),
                Gap::PLAYER => about_other(),
                _ => self.scoop.knows(gap, facts, of),
            }
        };
        let told = Told::nothing();
        let intros = self.fitting_with(place, &told, knows);
        let intro = first_by(intros, |_| Some(()), random)?;
        Some(Passage {
            excerpt: intro.id.clone(),
            said: Some(Said {
                quote: id.clone(),
                speaker: speaker.clone(),
            }),
            player,
        })
    }

    /// The team whose side the article tells.
    fn party_of(&self, about: &[F]) -> Party {
        let by_player = who(about, self.scoop, &[].into()).flatten();
        let by_player = by_player.and_then(|player| self.scoop.party(&player));
        let by_fact = || about.first().map_or(Party::Winner, Fact::party);
        by_player.unwrap_or_else(by_fact)
    }

    fn speaks_for(&self, one: &Sayable<'_, F>) -> Option<Party> {
        one.speakers.first().and_then(|one| self.scoop.party(one))
    }

    /// Every quote that is true, with everyone who could say it.
    fn sayable(&self) -> impl Iterator<Item = Sayable<'a, F>> {
        self.quotes.iter().filter_map(move |(id, one)| {
            let rule = &one.rule;
            let about = who(&rule.when, self.scoop, &[].into())?;
            let of = about.as_ref();
            let knows = |gap: &Gap| *gap == Gap::SPEAKER || self.scoop.knows(*gap, &rule.when, of);
            let is_true = !rule.unless.iter().any(|fact| self.scoop.holds(fact, of))
                && one.gaps.iter().all(knows);
            if !is_true {
                return None;
            }
            let players = self.scoop.players().iter();
            let speakers = players.filter(|player| self.can_say(rule, player, of));
            let speakers: Vec<&PlayerId> = speakers.collect();
            (!speakers.is_empty()).then_some(Sayable {
                id,
                one,
                speakers,
                about,
            })
        })
    }

    /// Whether this player could say something that is about `of`.
    fn can_say(&self, rule: &QuoteRule<F>, player: &PlayerId, of: Option<&PlayerId>) -> bool {
        let party = self.scoop.party(player);
        let is_them = of == Some(player);
        let is_teammate = || !is_them && of.is_some_and(|of| self.scoop.party(of) == party);
        let suits = match rule.voice {
            Voice::Winner => party == Some(Party::Winner),
            Voice::Loser => party == Some(Party::Loser),
            Voice::Teammate => is_teammate(),
            Voice::Player => is_them,
            // They speak before a match.
            Voice::Talker | Voice::Target => false,
        };
        let has_nature = |nature| self.scoop.is(player, nature);
        suits && self.scoop.is_asked(player) && rule.nature.is_none_or(has_nature)
    }
}
