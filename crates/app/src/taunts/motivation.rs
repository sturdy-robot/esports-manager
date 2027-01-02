// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Who goes into a match with more motivation.

use std::collections::BTreeSet;

use domain::{Date, PlayerId, Reaction, TAUNT_DAYS, TeamId, days_before};
use moba::LineUp;

use super::AboutTaunt;
use crate::{BrokenSave, MatchId, Save};

/// What was said before the matches of a day.
pub(crate) struct Provoked(Vec<AboutTaunt>);

impl Provoked {
    pub(crate) fn before(save: &mut dyn Save, day: Date) -> Result<Self, BrokenSave> {
        let all = save.taunts(days_before(day, TAUNT_DAYS))?.into_iter();
        Ok(Self(all.map(|(_, about)| about).collect()))
    }

    /// Everyone of a team who wants to win this match even more.
    pub(crate) fn motivated<'a>(
        &'a self,
        of: &'a MatchId,
        (team, line_up): (&'a TeamId, &'a LineUp<'_>),
    ) -> BTreeSet<&'a PlayerId> {
        let taunts = self.0.iter().filter(|about| about.next == *of);
        let taunts: Vec<&AboutTaunt> = taunts.collect();
        let members = line_up.members().map(|member| member.id);
        members
            .filter(|player| taunts.iter().any(|about| about.motivates(team, player)))
            .collect()
    }
}

impl AboutTaunt {
    /// Whether it makes a player want to win even more.
    fn motivates(&self, team: &TeamId, player: &PlayerId) -> bool {
        let (rival, rivals) = &self.rival;
        let is_about_them = rivals == team && (self.is_about_team || rival == player);
        is_about_them && self.reaction == Reaction::Motivated
    }
}
