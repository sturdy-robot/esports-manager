// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Who provoked a rival before which match.

use app::AboutTaunt;
use diesel::prelude::*;
use diesel::sqlite::Sqlite;
use domain::{Date, Reaction};

use crate::SaveError;
use crate::games::row_of;
use crate::news_rows::named;
use crate::rows::id;
use crate::schema::{articles, taunts};
use crate::tournament_read::match_at;
use crate::tournament_rows::date;

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = taunts, check_for_backend(Sqlite))]
struct TauntRow {
    of_match: i32,
    talker: String,
    talker_team: String,
    rival: String,
    rival_team: String,
    about_team: bool,
    talker_second: bool,
    reaction: String,
}

impl TauntRow {
    fn read(&self, connection: &mut SqliteConnection, of: &str) -> Result<AboutTaunt, SaveError> {
        let reaction = (self.reaction.as_str(), "reaction", of);
        Ok(AboutTaunt {
            next: match_at(connection, self.of_match)?,
            talker: (
                id(&self.talker, "player", of)?,
                id(&self.talker_team, "team", of)?,
            ),
            rival: (
                id(&self.rival, "player", of)?,
                id(&self.rival_team, "team", of)?,
            ),
            is_about_team: self.about_team,
            is_talker_second: self.talker_second,
            reaction: named(Reaction::ALL, reaction_text, reaction)?,
        })
    }
}

/// Keeps one, and returns its row.
pub(crate) fn add(connection: &mut SqliteConnection, about: &AboutTaunt) -> Result<i32, SaveError> {
    let AboutTaunt {
        next,
        talker,
        rival,
        is_about_team,
        is_talker_second,
        reaction,
    } = about;
    let Some(of_match) = row_of(connection, next)? else {
        return Err(diesel::result::Error::NotFound.into());
    };
    Ok(diesel::insert_into(taunts::table)
        .values(TauntRow {
            of_match,
            talker: talker.0.to_string(),
            talker_team: talker.1.to_string(),
            rival: rival.0.to_string(),
            rival_team: rival.1.to_string(),
            about_team: *is_about_team,
            talker_second: *is_talker_second,
            reaction: reaction_text(*reaction).to_owned(),
        })
        .returning(taunts::id)
        .get_result(connection)?)
}

pub(crate) fn one(
    connection: &mut SqliteConnection,
    row: i32,
    of: &str,
) -> Result<AboutTaunt, SaveError> {
    let row: TauntRow = taunts::table
        .find(row)
        .select(TauntRow::as_select())
        .first(connection)?;
    row.read(connection, of)
}

/// Everyone who did it since this day, and when.
pub(crate) fn since(
    connection: &mut SqliteConnection,
    day: Date,
) -> Result<Vec<(Date, AboutTaunt)>, SaveError> {
    let rows: Vec<(i32, String, TauntRow)> = articles::table
        .inner_join(taunts::table)
        .filter(articles::day.ge(day.to_string()))
        .order(articles::number)
        .select((articles::number, articles::day, TauntRow::as_select()))
        .load(connection)?;
    rows.iter()
        .map(|(number, day, row)| {
            let of = format!("article {number}");
            Ok((date(day, &of)?, row.read(connection, &of)?))
        })
        .collect()
}

const fn reaction_text(reaction: Reaction) -> &'static str {
    match reaction {
        Reaction::Motivated => "motivated",
        Reaction::Unmoved => "unmoved",
        Reaction::Hurt => "hurt",
    }
}
