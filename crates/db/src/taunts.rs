// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Who provoked a rival before or after which match.

use app::{AboutTaunt, Action, KeptTaunt, Response};
use diesel::prelude::*;
use diesel::sqlite::Sqlite;
use domain::{Date, Moment, QuoteId, Reaction, Stand};

use crate::SaveError;
use crate::games::row_of;
use crate::news_rows::named;
use crate::rows::{bad, id};
use crate::schema::{article_quotes, articles, taunts};
use crate::tournament_read::match_at;
use crate::tournament_rows::date;

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = taunts, check_for_backend(Sqlite))]
struct TauntRow {
    of_match: i32,
    after_win: bool,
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
            of_match: match_at(connection, self.of_match)?,
            moment: if self.after_win {
                Moment::AfterWin
            } else {
                Moment::BeforeMatch
            },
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

/// What a coach did about it.
#[derive(Queryable, Selectable, AsChangeset)]
#[diesel(table_name = taunts, check_for_backend(Sqlite))]
struct ResponseRow {
    response: Option<String>,
    responded: Option<String>,
    talk: Option<i32>,
}

impl ResponseRow {
    fn new(Response { day, action }: Response) -> Result<Self, SaveError> {
        let (text, talk) = match action {
            Action::Talk(number) => {
                let number =
                    i32::try_from(number).map_err(|_| bad(&number, "talk", "a provocation"))?;
                (TALK, Some(number))
            }
            Action::Stand(stand) => (stand_text(stand), None),
        };
        Ok(Self {
            response: Some(text.to_owned()),
            responded: Some(day.to_string()),
            talk,
        })
    }

    fn read(&self, of: &str) -> Result<Option<Response>, SaveError> {
        let (Some(response), Some(responded)) = (&self.response, &self.responded) else {
            return Ok(None);
        };
        let action = if let Some(talk) = self.talk {
            Action::Talk(u32::try_from(talk).map_err(|_| bad(&talk, "talk", of))?)
        } else {
            let stand = (response.as_str(), "response", of);
            Action::Stand(named(Stand::ALL, stand_text, stand)?)
        };
        Ok(Some(Response {
            day: date(responded, of)?,
            action,
        }))
    }
}

/// Keeps what the coach did about the provocation in an article. They can't do two
/// things about it.
pub(crate) fn respond(
    connection: &mut SqliteConnection,
    article: u32,
    response: Response,
) -> Result<(), SaveError> {
    let of = format!("article {article}");
    let article = i32::try_from(article).map_err(|_| bad(&article, "number", &of))?;
    let taunt = articles::table
        .find(article)
        .select(articles::taunt.assume_not_null());
    let open = taunts::table
        .filter(taunts::id.eq_any(taunt))
        .filter(taunts::response.is_null());
    let kept = diesel::update(open)
        .set(ResponseRow::new(response)?)
        .execute(connection)?;
    if kept == 1 {
        Ok(())
    } else {
        Err(diesel::result::Error::NotFound.into())
    }
}

/// Keeps one, and returns its row.
pub(crate) fn add(connection: &mut SqliteConnection, about: &AboutTaunt) -> Result<i32, SaveError> {
    let AboutTaunt {
        of_match,
        moment,
        talker,
        rival,
        is_about_team,
        is_talker_second,
        reaction,
    } = about;
    let Some(of_match) = row_of(connection, of_match)? else {
        return Err(diesel::result::Error::NotFound.into());
    };
    Ok(diesel::insert_into(taunts::table)
        .values(TauntRow {
            of_match,
            after_win: *moment == Moment::AfterWin,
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

/// Every one since this day, and what the coach did about it.
pub(crate) fn since(
    connection: &mut SqliteConnection,
    day: Date,
) -> Result<Vec<KeptTaunt>, SaveError> {
    let rows: Vec<(i32, String, TauntRow, ResponseRow)> = articles::table
        .inner_join(taunts::table)
        .filter(articles::day.ge(day.to_string()))
        .order(articles::number)
        .select((
            articles::number,
            articles::day,
            TauntRow::as_select(),
            ResponseRow::as_select(),
        ))
        .load(connection)?;
    rows.iter()
        .map(|(number, day, row, response)| {
            let of = format!("article {number}");
            Ok(KeptTaunt {
                article: u32::try_from(*number).map_err(|_| bad(number, "number", &of))?,
                day: date(day, &of)?,
                about: row.read(connection, &of)?,
                said: said_in(connection, *number, &of)?,
                response: response.read(&of)?,
            })
        })
        .collect()
}

/// What the one who provoked the rival said. In an article, they speak first.
fn said_in(
    connection: &mut SqliteConnection,
    article: i32,
    of: &str,
) -> Result<QuoteId, SaveError> {
    let quote: String = article_quotes::table
        .filter(article_quotes::article.eq(article))
        .order(article_quotes::place)
        .select(article_quotes::quote)
        .first(connection)?;
    id(&quote, "quote", of)
}

const TALK: &str = "talk";

const fn stand_text(stand: Stand) -> &'static str {
    match stand {
        Stand::Back => "back",
        Stand::ToneDown => "tone_down",
    }
}

const fn reaction_text(reaction: Reaction) -> &'static str {
    match reaction {
        Reaction::Motivated => "motivated",
        Reaction::Unmoved => "unmoved",
        Reaction::Hurt => "hurt",
    }
}
