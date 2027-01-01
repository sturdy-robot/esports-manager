// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rows of a bracket's rules. They follow the rules of `rows`.

use diesel::prelude::*;
use diesel::sqlite::Sqlite;
use domain::{BracketMatch, Count, Key, Side};

use crate::SaveError;
use crate::rows::bad;
use crate::schema::{bracket_matches, bracket_places};
use crate::tournament_rows::{best_of, date, key};

fn side_text(side: &Side) -> String {
    match side {
        Side::Seed(seed) => format!("seed:{}", seed.get()),
        Side::Winner(key) => format!("winner:{key}"),
        Side::Loser(key) => format!("loser:{key}"),
    }
}

fn read_side(text: &str, of: &str) -> Result<Side, SaveError> {
    let side = match text.split_once(':') {
        Some(("seed", seed)) => seed.parse().ok().and_then(Count::new).map(Side::Seed),
        Some(("winner", key)) => Key::new(key).map(Side::Winner),
        Some(("loser", key)) => Key::new(key).map(Side::Loser),
        _ => None,
    };
    side.ok_or_else(|| bad(text, "side", of))
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = bracket_matches, check_for_backend(Sqlite))]
pub(crate) struct BracketMatchRow {
    stage: i32,
    place: i32,
    key: String,
    date: String,
    best_of: i32,
    first_side: String,
    second_side: String,
}

impl BracketMatchRow {
    pub(crate) fn new(stage: i32, place: i32, key: &Key, one: &BracketMatch) -> Self {
        let BracketMatch {
            date,
            best_of,
            sides: (first, second),
        } = one;
        Self {
            stage,
            place,
            key: key.to_string(),
            date: date.to_string(),
            best_of: best_of.games().into(),
            first_side: side_text(first),
            second_side: side_text(second),
        }
    }

    pub(crate) fn read(&self, of: &str) -> Result<(Key, BracketMatch), SaveError> {
        let sides = (
            read_side(&self.first_side, of)?,
            read_side(&self.second_side, of)?,
        );
        let one = BracketMatch {
            date: date(&self.date, of)?,
            best_of: best_of(self.best_of, of)?,
            sides,
        };
        Ok((key(&self.key, of)?, one))
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = bracket_places, check_for_backend(Sqlite))]
pub(crate) struct BracketPlaceRow {
    stage: i32,
    place: i32,
    side: String,
}

impl BracketPlaceRow {
    pub(crate) fn new(stage: i32, place: i32, side: &Side) -> Self {
        Self {
            stage,
            place,
            side: side_text(side),
        }
    }

    pub(crate) fn read(&self, of: &str) -> Result<Side, SaveError> {
        read_side(&self.side, of)
    }
}
