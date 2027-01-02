// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Writes down what each gap of an article stands for today.

use std::collections::BTreeMap;

use domain::{Gap, Passage, PlayerId, Said, StorylineId, Subject};
use rand::{Rng, RngExt};

use super::scoop::{MatchScoop, is_in_article};
use super::{NewsChoices, UsedExcerpt, UsedQuote, Value};
use crate::news_fact::NewsFact;

/// What the gaps of an article about a match can stand for.
pub(super) struct Filler<'a> {
    pub(super) choices: &'a NewsChoices,
    /// The storylines of the match, with their facts.
    pub(super) lines: &'a [(StorylineId, Vec<NewsFact>)],
    pub(super) scoop: &'a MatchScoop<'a>,
}

impl Filler<'_> {
    pub(super) fn passage(&self, passage: Passage, random: &mut impl Rng) -> Option<UsedExcerpt> {
        let Passage {
            excerpt: id,
            said,
            player,
        } = passage;
        let one = self.choices.excerpts.get(&id)?;
        let facts = match &one.rule.subject {
            Subject::Any => &[],
            Subject::Facts(facts) => facts.as_slice(),
            Subject::Storyline(of) => {
                let mut lines = self.lines.iter();
                lines.find(|(id, _)| id == of)?.1.as_slice()
            }
        };
        let about = player.as_ref();
        let mut values: BTreeMap<String, Value> = self.values(&one.gaps, facts, about).collect();
        values.extend(about.map(|player| named(Gap::PLAYER, Value::Player(player.clone()))));
        let said = said.and_then(|said| self.quote(said, about, &mut values, random));
        Some(UsedExcerpt {
            pick: random.random(),
            id,
            values,
            said,
        })
    }

    /// Adds who speaks, and everything that the quote names, to `values`.
    fn quote(
        &self,
        Said { quote: id, speaker }: Said,
        about: Option<&PlayerId>,
        values: &mut BTreeMap<String, Value>,
        random: &mut impl Rng,
    ) -> Option<UsedQuote> {
        let quote = self.choices.quotes.get(&id)?;
        values.extend(self.values(&quote.gaps, &quote.rule.when, about));
        let role = self.scoop.value(Gap::ROLE, &[], Some(&speaker));
        values.extend(role.map(|role| named(Gap::SPEAKER_ROLE, role)));
        values.extend([named(Gap::SPEAKER, Value::Player(speaker))]);
        Some(UsedQuote {
            pick: random.random(),
            id,
        })
    }

    /// The article itself already knows some of the gaps.
    fn values<'b>(
        &'b self,
        gaps: impl IntoIterator<Item = &'b Gap> + 'b,
        facts: &'b [NewsFact],
        about: Option<&'b PlayerId>,
    ) -> impl Iterator<Item = (String, Value)> + 'b {
        let own = gaps.into_iter().filter(|gap| !is_in_article(**gap));
        // The words for a role follow the gender of its player.
        let with_player = own.flat_map(|gap| {
            let of = (*gap == Gap::TARGET_ROLE).then_some(Gap::TARGET);
            [*gap].into_iter().chain(of)
        });
        with_player.filter_map(move |gap| Some(named(gap, self.scoop.value(gap, facts, about)?)))
    }
}

pub(super) fn named(gap: Gap, value: Value) -> (String, Value) {
    (gap.as_str().to_owned(), value)
}
