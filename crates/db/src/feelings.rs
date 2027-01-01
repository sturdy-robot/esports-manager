// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How each player feels, and what they are like. Morale and trust have columns
//! of their own in `players`.

use std::collections::BTreeMap;

use diesel::prelude::*;
use diesel::sqlite::Sqlite;
use domain::{Listener, Morale, Personality, PlayerId, Trait, Trust};

use crate::SaveError;
use crate::rows::{bad, id};
use crate::schema::{personalities, players};

type Values<T> = BTreeMap<PlayerId, T>;

/// Everyone who isn't okay.
pub(crate) fn morale(connection: &mut SqliteConnection) -> Result<Values<Morale>, SaveError> {
    let rows: Vec<(String, i32)> = players::table
        .filter(players::morale.ne(points(Morale::OKAY)))
        .select((players::id, players::morale))
        .load(connection)?;
    values(&rows, "morale", Morale::new)
}

/// Everyone whose trust isn't where it started.
pub(crate) fn trust(connection: &mut SqliteConnection) -> Result<Values<Trust>, SaveError> {
    let rows: Vec<(String, i32)> = players::table
        .filter(players::trust.ne(points(Trust::START)))
        .select((players::id, players::trust))
        .load(connection)?;
    values(&rows, "trust", Trust::new)
}

fn values<T>(
    rows: &[(String, i32)],
    what: &'static str,
    value: impl Fn(i64) -> Option<T>,
) -> Result<Values<T>, SaveError> {
    rows.iter()
        .map(|(player, points)| {
            let value = value(i64::from(*points)).ok_or_else(|| bad(points, what, player))?;
            Ok((id(player, "id", player)?, value))
        })
        .collect()
}

pub(crate) fn change(
    connection: &mut SqliteConnection,
    morale: &Values<Morale>,
    trust: &Values<Trust>,
) -> Result<(), SaveError> {
    let mut kept = 0;
    for (player, value) in morale {
        kept += diesel::update(players::table.find(player.to_string()))
            .set(players::morale.eq(points(*value)))
            .execute(connection)?;
    }
    for (player, value) in trust {
        kept += diesel::update(players::table.find(player.to_string()))
            .set(players::trust.eq(points(*value)))
            .execute(connection)?;
    }
    if kept == morale.len() + trust.len() {
        Ok(())
    } else {
        Err(diesel::result::Error::NotFound.into())
    }
}

/// What a player is like. They are already in the save.
pub(crate) fn begin(
    connection: &mut SqliteConnection,
    player: &PlayerId,
    listener: Listener,
) -> Result<(), SaveError> {
    let Listener { personality, trust } = listener;
    diesel::insert_into(personalities::table)
        .values(PersonalityRow::new(player, personality))
        .execute(connection)?;
    change(
        connection,
        &Values::new(),
        &[(player.clone(), trust)].into(),
    )
}

pub(crate) fn personality(
    connection: &mut SqliteConnection,
    player: &PlayerId,
) -> Result<Personality, SaveError> {
    personalities::table
        .find(player.to_string())
        .select(PersonalityRow::as_select())
        .first(connection)?
        .read()
}

/// How the save writes a value.
pub(crate) fn points(value: impl Into<u8>) -> i32 {
    value.into().into()
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = personalities, check_for_backend(Sqlite))]
struct PersonalityRow {
    player: String,
    ambition: i32,
    loyalty: i32,
    temper: i32,
    work_ethic: i32,
    ego: i32,
    sociability: i32,
}

impl PersonalityRow {
    fn new(player: &PlayerId, personality: Personality) -> Self {
        let Personality {
            ambition,
            loyalty,
            temper,
            work_ethic,
            ego,
            sociability,
        } = personality;
        Self {
            player: player.to_string(),
            ambition: points(ambition),
            loyalty: points(loyalty),
            temper: points(temper),
            work_ethic: points(work_ethic),
            ego: points(ego),
            sociability: points(sociability),
        }
    }

    fn read(&self) -> Result<Personality, SaveError> {
        let value = |points: i32, what| {
            Trait::new(points.into()).ok_or_else(|| bad(&points, what, &self.player))
        };
        Ok(Personality {
            ambition: value(self.ambition, "ambition")?,
            loyalty: value(self.loyalty, "loyalty")?,
            temper: value(self.temper, "temper")?,
            work_ethic: value(self.work_ethic, "work ethic")?,
            ego: value(self.ego, "ego")?,
            sociability: value(self.sociability, "sociability")?,
        })
    }
}
