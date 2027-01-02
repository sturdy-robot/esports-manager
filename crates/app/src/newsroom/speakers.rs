// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Who can speak after a match.

use domain::{BeforeMatch, Description, Mark, Party, PlayerId, Speakers};

use super::scoop::MatchScoop;

impl Speakers for MatchScoop<'_> {
    fn party(&self, player: &PlayerId) -> Option<Party> {
        self.party_of(player)
    }

    fn is_asked(&self, player: &PlayerId) -> bool {
        let has_talked = self.before_of(player) == BeforeMatch::Talked;
        has_talked || self.mark_of(player).is_some_and(|mark| mark > Mark::Bad)
    }

    fn is(&self, player: &PlayerId, nature: Description) -> bool {
        let own = self.natures.get(player);
        own.is_some_and(|own| own.contains(&nature))
    }
}
