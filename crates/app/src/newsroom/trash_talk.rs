// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What rivals said before a match, for those who write about its result.

use std::collections::BTreeMap;

use domain::{BeforeMatch, Date, Moment, PlayerId, QuoteId, TAUNT_DAYS, days_before};

use crate::{BrokenSave, MatchId, Save};

/// What everyone in a match had to do with trash talk before it.
pub(super) struct TrashTalk(BTreeMap<PlayerId, Part>);

struct Part {
    did: BeforeMatch,
    /// The other one of the two rivals.
    other: PlayerId,
    /// What the one who started it said.
    said: QuoteId,
}

impl TrashTalk {
    pub(super) fn read(
        save: &mut dyn Save,
        (of, day): (&MatchId, Date),
    ) -> Result<Self, BrokenSave> {
        let mut parts = BTreeMap::new();
        for kept in save.taunts(days_before(day, TAUNT_DAYS))? {
            if !kept.about.is_before(of) {
                continue;
            }
            let (talker, rival) = (kept.about.talker.0, kept.about.rival.0);
            let part = |did, other: &PlayerId| Part {
                did,
                other: other.clone(),
                said: kept.said.clone(),
            };
            let challenged = part(BeforeMatch::Challenged, &talker);
            // What someone said is more than what they heard.
            parts.insert(talker, part(BeforeMatch::Talked, &rival));
            parts.entry(rival).or_insert(challenged);
        }
        Ok(Self(parts))
    }

    pub(super) fn of(&self, player: &PlayerId) -> BeforeMatch {
        self.0
            .get(player)
            .map_or(BeforeMatch::Quiet, |part| part.did)
    }

    /// The rival that someone talked to, or who talked to them.
    pub(super) fn other(&self, player: &PlayerId) -> Option<&PlayerId> {
        Some(&self.0.get(player)?.other)
    }

    /// What was said between someone and that rival.
    pub(super) fn said(&self, player: &PlayerId) -> Option<&QuoteId> {
        Some(&self.0.get(player)?.said)
    }
}

/// The matches around this day before which someone provoked a rival.
pub(super) fn matches_with_words(
    save: &mut dyn Save,
    day: Date,
) -> Result<Vec<MatchId>, BrokenSave> {
    let taunts = save.taunts(days_before(day, TAUNT_DAYS))?.into_iter();
    let before = taunts.filter(|kept| kept.about.moment == Moment::BeforeMatch);
    Ok(before.map(|kept| kept.about.of_match).collect())
}
