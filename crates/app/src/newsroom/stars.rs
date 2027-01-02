// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Who the best players of a league are.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use domain::PlayerId;
use moba::PlayerRecord;

use crate::results::GameRecords;
use crate::{BrokenSave, MatchId, Save};

/// How many stars a league has.
const STARS: usize = 5;

/// A player can be one after this many matches.
const PLAYED: u32 = 3;

/// The players with the best marks in the matches of this tournament that the save
/// has from this season.
pub(super) fn of(save: &mut dyn Save, id: &MatchId) -> Result<BTreeSet<PlayerId>, BrokenSave> {
    let mut marks: BTreeMap<PlayerId, (u32, u32)> = BTreeMap::new();
    for GameRecords::Moba(games) in save.season_games(&id.tournament, id.season)? {
        let teams = games.iter().flat_map(|game| [&game.teams.0, &game.teams.1]);
        for sum in PlayerRecord::of_match(teams) {
            let (total, count) = marks.entry(sum.player).or_default();
            *total += sum.mark.step();
            *count += 1;
        }
    }
    let mut best: Vec<_> = marks
        .into_iter()
        .filter(|(_, (_, count))| *count >= PLAYED)
        .map(|(player, (total, count))| (Reverse(total * 1000 / count), player))
        .collect();
    best.sort_unstable();
    Ok(best
        .into_iter()
        .take(STARS)
        .map(|(_, player)| player)
        .collect())
}
