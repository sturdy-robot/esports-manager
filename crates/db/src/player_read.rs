// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! One player, and the matches they played.

use app::MatchId;
use diesel::prelude::*;
use domain::{Match, PlayerId, Score};
use moba::Player;

use crate::SaveError;
use crate::moba_rows::MobaPlayerRow;
use crate::read::{person, player_of};
use crate::rows::PlayerRow;
use crate::schema::{matches, moba_game_players, moba_games, moba_players, players};
use crate::tournament_read::match_at;
use crate::tournament_rows::MatchRow;

/// One player, or nothing if the save doesn't have them.
pub(crate) fn player(
    connection: &mut SqliteConnection,
    id: &PlayerId,
) -> Result<Option<Player>, SaveError> {
    let row: Option<(PlayerRow, MobaPlayerRow)> = players::table
        .inner_join(moba_players::table)
        .filter(players::id.eq(id.to_string()))
        .select((PlayerRow::as_select(), MobaPlayerRow::as_select()))
        .first(connection)
        .optional()?;
    let Some((row, moba)) = row else {
        return Ok(None);
    };
    let spoken = person(connection, id)?.languages;
    let (_, player) = player_of(&row, &moba, spoken)?;
    Ok(Some(player))
}

/// Every match that is over and in which a player took part. The newest comes
/// first.
pub(crate) fn matches_of(
    connection: &mut SqliteConnection,
    player: &PlayerId,
) -> Result<Vec<(MatchId, Match, Score)>, SaveError> {
    let player = player.to_string();
    let of_match: Vec<i32> = moba_games::table
        .inner_join(moba_game_players::table)
        .filter(moba_game_players::player.eq(&player))
        .select(moba_games::of_match)
        .distinct()
        .load(connection)?;
    let rows: Vec<(i32, MatchRow)> = matches::table
        .filter(matches::id.eq_any(of_match))
        .filter(matches::first_games.is_not_null())
        .order((matches::date.desc(), matches::id.desc()))
        .select((matches::id, MatchRow::as_select()))
        .load(connection)?;
    let mut all = Vec::new();
    for (row, game) in rows {
        if let (game, Some(score)) = game.read(&player)? {
            all.push((match_at(connection, row)?, game, score));
        }
    }
    Ok(all)
}
