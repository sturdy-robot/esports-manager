// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Who goes into a match with more motivation.

use std::collections::BTreeSet;

use domain::{Moment, PlayerId, Reaction, TAUNT_DAYS, TeamId, days_before};
use moba::LineUp;

use super::league::is_between;
use super::{AboutTaunt, played};
use crate::results::DayResult;
use crate::{BrokenSave, DueMatch, Save};

/// What two teams said about each other before a match.
pub(crate) struct Provoked(Vec<AboutTaunt>);

impl Provoked {
    /// What was said in the last days before this match, and after the last one
    /// between the two teams in the same split. `results` has what was played today.
    pub(crate) fn before(
        save: &mut dyn Save,
        DueMatch { id, game }: &DueMatch,
        results: &[DayResult],
    ) -> Result<Self, BrokenSave> {
        let matches = played::matches(save, (&id.tournament, &id.split), results)?;
        let between = matches.iter().filter(|one| {
            let (first, second) = &game.teams;
            one.score.is_some() && is_between(&one.game, first, second)
        });
        let last = between.max_by_key(|one| one.game.date);
        let soon = days_before(game.date, TAUNT_DAYS);
        let since = last.map_or(soon, |last| last.game.date.min(soon));
        let is_after_last = |about: &AboutTaunt| {
            let of = &about.of_match;
            about.moment == Moment::AfterWin
                && (&of.tournament, &of.split) == (&id.tournament, &id.split)
                && last.is_some_and(|last| (&last.stage, last.number) == (&of.stage, of.number))
        };
        let all = save.taunts(since)?.into_iter().map(|one| one.about);
        Ok(Self(
            all.filter(|about| about.is_before(id) || is_after_last(about))
                .collect(),
        ))
    }

    /// Everyone of a team who wants to win this match even more.
    pub(crate) fn motivated<'a>(
        &'a self,
        (team, line_up): (&'a TeamId, &'a LineUp<'_>),
    ) -> BTreeSet<&'a PlayerId> {
        let members = line_up.members().map(|member| member.id);
        members
            .filter(|player| self.0.iter().any(|about| about.motivates(team, player)))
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
