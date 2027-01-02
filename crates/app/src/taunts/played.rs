// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The matches of a split, also those of today.

use std::collections::BTreeMap;

use domain::{Key, Mark, PlayerId, TournamentId};
use moba::PlayerRecord;

use crate::results::DayResult;
use crate::{BrokenSave, GameRecords, KeptMatch, MatchId, Save};

/// The matches of a split. `results` has those of today that the save doesn't have
/// yet. On the evening after a match of the user's team, it has them all.
pub(super) fn matches(
    save: &mut dyn Save,
    (tournament, split): (&TournamentId, &Key),
    results: &[DayResult],
) -> Result<Vec<KeptMatch>, BrokenSave> {
    let mut all = save.matches(tournament, split)?;
    for DayResult { due, score, .. } in results {
        let id = &due.id;
        if (&id.tournament, &id.split) != (tournament, split) {
            continue;
        }
        let mut known = all.iter_mut();
        if let Some(known) = known.find(|one| (&one.stage, one.number) == (&id.stage, id.number)) {
            known.score = Some(*score);
        } else {
            all.push(KeptMatch {
                stage: id.stage.clone(),
                number: id.number,
                game: due.game.clone(),
                score: Some(*score),
            });
        }
    }
    Ok(all)
}

/// How well everyone did in a match that is over.
pub(super) fn marks(
    save: &mut dyn Save,
    id: &MatchId,
    results: &[DayResult],
) -> Result<BTreeMap<PlayerId, Mark>, BrokenSave> {
    let today = results.iter().find(|one| one.due.id == *id);
    let GameRecords::Moba(games) = match today {
        Some(result) => result.games.clone(),
        None => save.games(id)?,
    };
    let teams = games.iter().flat_map(|game| [&game.teams.0, &game.teams.1]);
    let all = PlayerRecord::of_match(teams).into_iter();
    Ok(all.map(|one| (one.player, one.mark)).collect())
}
