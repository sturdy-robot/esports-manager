// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The talks between the coach and the players.

use app::{Ending, KeptTalk, Talk};
use diesel::prelude::*;
use diesel::sqlite::Sqlite;
use domain::{Approach, Outcome, Topic};

use crate::SaveError;
use crate::rows::{bad, id};
use crate::schema::talks;
use crate::tournament_rows::date;

/// Every talk, in order.
pub(crate) fn read(connection: &mut SqliteConnection) -> Result<Vec<KeptTalk>, SaveError> {
    let rows: Vec<TalkRow> = talks::table
        .order(talks::number)
        .select(TalkRow::as_select())
        .load(connection)?;
    rows.iter().map(TalkRow::read).collect()
}

/// Adds a talk after all the others.
pub(crate) fn add(connection: &mut SqliteConnection, talk: &Talk) -> Result<(), SaveError> {
    let Talk {
        player,
        topic,
        rival,
        asked,
    } = talk;
    let last: Option<i32> = talks::table
        .select(diesel::dsl::max(talks::number))
        .first(connection)?;
    diesel::insert_into(talks::table)
        .values((
            talks::number.eq(last.unwrap_or(0) + 1),
            talks::player.eq(player.to_string()),
            talks::topic.eq(topic_text(*topic)),
            talks::rival.eq(rival.to_string()),
            talks::asked.eq(asked.to_string()),
        ))
        .execute(connection)?;
    Ok(())
}

/// Adds a talk that is already over.
pub(crate) fn held(connection: &mut SqliteConnection, kept: &KeptTalk) -> Result<(), SaveError> {
    add(connection, &kept.talk)?;
    kept.ending
        .map_or(Ok(()), |ending| end(connection, kept.number, ending))
}

/// Ends a talk. One that is over can't end again.
pub(crate) fn end(
    connection: &mut SqliteConnection,
    number: u32,
    ending: Ending,
) -> Result<(), SaveError> {
    let Ending {
        day,
        approach,
        outcome,
    } = ending;
    let of = format!("talk {number}");
    let open = talks::table
        .filter(talks::number.eq(i32::try_from(number).map_err(|_| bad(&number, "number", &of))?))
        .filter(talks::outcome.is_null());
    let kept = diesel::update(open)
        .set((
            talks::ended.eq(day.to_string()),
            talks::approach.eq(approach.map(approach_text)),
            talks::outcome.eq(outcome_text(outcome)),
        ))
        .execute(connection)?;
    if kept == 1 {
        Ok(())
    } else {
        Err(diesel::result::Error::NotFound.into())
    }
}

#[derive(Queryable, Selectable)]
#[diesel(table_name = talks, check_for_backend(Sqlite))]
struct TalkRow {
    number: i32,
    player: String,
    topic: String,
    rival: String,
    asked: String,
    ended: Option<String>,
    approach: Option<String>,
    outcome: Option<String>,
}

impl TalkRow {
    fn read(&self) -> Result<KeptTalk, SaveError> {
        let of = format!("talk {}", self.number);
        let number = u32::try_from(self.number).map_err(|_| bad(&self.number, "number", &of))?;
        let topic = find(&Topic::ALL, topic_text, &self.topic);
        let talk = Talk {
            player: id(&self.player, "player", &of)?,
            topic: topic.ok_or_else(|| bad(&self.topic, "topic", &of))?,
            rival: id(&self.rival, "rival", &of)?,
            asked: date(&self.asked, &of)?,
        };
        Ok(KeptTalk {
            number,
            talk,
            ending: self.ending(&of)?,
        })
    }

    fn ending(&self, of: &str) -> Result<Option<Ending>, SaveError> {
        let (Some(ended), Some(outcome)) = (&self.ended, &self.outcome) else {
            return Ok(None);
        };
        let approach = self.approach.as_ref().map(|text| {
            find(&APPROACHES, approach_text, text).ok_or_else(|| bad(text, "approach", of))
        });
        let known = find(&OUTCOMES, outcome_text, outcome);
        Ok(Some(Ending {
            day: date(ended, of)?,
            approach: approach.transpose()?,
            outcome: known.ok_or_else(|| bad(outcome, "outcome", of))?,
        }))
    }
}

fn find<T: Copy>(all: &[T], text_of: impl Fn(T) -> &'static str, text: &str) -> Option<T> {
    all.iter().copied().find(|one| text_of(*one) == text)
}

const fn topic_text(topic: Topic) -> &'static str {
    match topic {
        Topic::LosingStreak => "losing_streak",
        Topic::SurpriseWin => "surprise_win",
        Topic::Provoked => "provoked",
        Topic::HurtByRival => "hurt_by_rival",
    }
}

const APPROACHES: [Approach; 4] = [
    Approach::Listen,
    Approach::Encourage,
    Approach::BeDirect,
    Approach::DemandMore,
];

const fn approach_text(approach: Approach) -> &'static str {
    match approach {
        Approach::Listen => "listen",
        Approach::Encourage => "encourage",
        Approach::BeDirect => "be_direct",
        Approach::DemandMore => "demand_more",
    }
}

const OUTCOMES: [Outcome; 5] = [
    Outcome::Great,
    Outcome::Good,
    Outcome::Cold,
    Outcome::Bad,
    Outcome::Ignored,
];

const fn outcome_text(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Great => "great",
        Outcome::Good => "good",
        Outcome::Cold => "cold",
        Outcome::Bad => "bad",
        Outcome::Ignored => "ignored",
    }
}
