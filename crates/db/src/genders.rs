// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The gender of a team's or a tournament's name, in each language.

use diesel::prelude::*;
use diesel::{SqliteConnection, insert_into};
use domain::{Locale, WordGender, WordGenders};

use crate::error::SaveError;
use crate::rows::bad;
use crate::schema::word_genders;

const ALL: [WordGender; 3] = [
    WordGender::Masculine,
    WordGender::Feminine,
    WordGender::Neuter,
];

const fn text(gender: WordGender) -> &'static str {
    match gender {
        WordGender::Masculine => "masculine",
        WordGender::Feminine => "feminine",
        WordGender::Neuter => "neuter",
    }
}

pub(crate) fn write(
    connection: &mut SqliteConnection,
    of: &str,
    genders: &WordGenders,
) -> Result<(), SaveError> {
    let rows: Vec<_> = genders
        .iter()
        .map(|(language, gender)| {
            (
                word_genders::thing.eq(of),
                word_genders::language.eq(language.to_string()),
                word_genders::gender.eq(text(gender)),
            )
        })
        .collect();
    insert_into(word_genders::table)
        .values(rows)
        .execute(connection)?;
    Ok(())
}

pub(crate) fn read(connection: &mut SqliteConnection, of: &str) -> Result<WordGenders, SaveError> {
    let rows: Vec<(String, String)> = word_genders::table
        .filter(word_genders::thing.eq(of))
        .select((word_genders::language, word_genders::gender))
        .load(connection)?;
    let read = |(language, gender): (String, String)| {
        let known = ALL.into_iter().find(|one| text(*one) == gender);
        Ok((
            Locale::new(&language).ok_or_else(|| bad(&language, "language", of))?,
            known.ok_or_else(|| bad(&gender, "gender", of))?,
        ))
    };
    rows.into_iter().map(read).collect()
}
