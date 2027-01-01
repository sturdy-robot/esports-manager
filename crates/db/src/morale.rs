// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How each player feels. It has a column of its own in `players`.

use std::collections::BTreeMap;

use diesel::prelude::*;
use domain::{Morale, PlayerId};

use crate::SaveError;
use crate::rows::{bad, id};
use crate::schema::players;

/// How the save writes it.
pub(crate) fn points(morale: Morale) -> i32 {
    u8::from(morale).into()
}

/// Everyone who isn't okay.
pub(crate) fn read(
    connection: &mut SqliteConnection,
) -> Result<BTreeMap<PlayerId, Morale>, SaveError> {
    let rows: Vec<(String, i32)> = players::table
        .filter(players::morale.ne(points(Morale::OKAY)))
        .select((players::id, players::morale))
        .load(connection)?;
    rows.iter()
        .map(|(player, points)| {
            let morale = Morale::new(i64::from(*points));
            let morale = morale.ok_or_else(|| bad(points, "morale", player))?;
            Ok((id(player, "id", "a player")?, morale))
        })
        .collect()
}

pub(crate) fn change(
    connection: &mut SqliteConnection,
    changed: &BTreeMap<PlayerId, Morale>,
) -> Result<(), SaveError> {
    for (player, morale) in changed {
        let kept = diesel::update(players::table.find(player.to_string()))
            .set(players::morale.eq(points(*morale)))
            .execute(connection)?;
        if kept != 1 {
            return Err(diesel::result::Error::NotFound.into());
        }
    }
    Ok(())
}
