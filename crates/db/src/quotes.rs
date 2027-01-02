// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What people can say in an article.

use std::collections::BTreeMap;

use app::NewsFact;
use diesel::prelude::*;
use diesel::sqlite::Sqlite;
use domain::{
    AvailableQuote, Description, Keyed, Locale, Quote, QuoteId, QuoteRule, ShortQuote, Template,
    Voice,
};

use crate::news::{all_gaps, in_each_language, texts};
use crate::news_rows::{facts, facts_text, named};
use crate::rows::{bad, id};
use crate::schema::{quote_texts, quotes};
use crate::{SaveError, articles};

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = quotes, check_for_backend(Sqlite))]
struct QuoteRow {
    id: String,
    voice: String,
    nature: Option<String>,
    facts: String,
    unless: String,
}

impl QuoteRow {
    fn new(id: &QuoteId, rule: &QuoteRule<NewsFact>) -> Self {
        let QuoteRule {
            voice,
            nature,
            when,
            unless,
        } = rule;
        Self {
            id: id.to_string(),
            voice: voice_text(*voice).to_owned(),
            nature: nature.map(|nature| nature_text(nature).to_owned()),
            facts: facts_text(when),
            unless: facts_text(unless),
        }
    }

    fn read(&self) -> Result<(QuoteId, QuoteRule<NewsFact>), SaveError> {
        let of = &self.id;
        let nature = self.nature.as_ref();
        let nature =
            nature.map(|nature| named(Description::ALL, nature_text, (nature, "nature", of)));
        let rule = QuoteRule {
            voice: named(Voice::ALL, voice_text, (&self.voice, "voice", of))?,
            nature: nature.transpose()?,
            when: facts(&self.facts, of)?,
            unless: facts(&self.unless, of)?,
        };
        Ok((id(of, "id", of)?, rule))
    }
}

pub(crate) fn begin(
    connection: &mut SqliteConnection,
    all: &BTreeMap<QuoteId, Quote<NewsFact>>,
) -> Result<(), SaveError> {
    for (id, Quote { rule, texts, short }) in all {
        diesel::insert_into(quotes::table)
            .values(QuoteRow::new(id, rule))
            .execute(connection)?;
        for (place, (language, words)) in (1..).zip(texts.iter()) {
            let short = short.as_ref().and_then(|short| short.get(language));
            diesel::insert_into(quote_texts::table)
                .values((
                    quote_texts::quote.eq(id.to_string()),
                    quote_texts::place.eq::<i32>(place),
                    quote_texts::language.eq(language.to_string()),
                    quote_texts::words.eq(words.to_string()),
                    quote_texts::short.eq(short.map(ToString::to_string)),
                ))
                .execute(connection)?;
        }
    }
    Ok(())
}

/// Every quote, and when an article last had it.
pub(crate) fn available(
    connection: &mut SqliteConnection,
) -> Result<BTreeMap<QuoteId, AvailableQuote<NewsFact>>, SaveError> {
    let texts = quote_texts::table
        .select((quote_texts::quote, quote_texts::words))
        .load(connection)?;
    let mut gaps = all_gaps(texts)?;
    let last_use = articles::last_quotes(connection)?;
    let rows: Vec<QuoteRow> = quotes::table
        .select(QuoteRow::as_select())
        .load(connection)?;
    rows.iter()
        .map(|row| {
            let (id, rule) = row.read()?;
            let available = AvailableQuote {
                rule,
                gaps: gaps.remove(&row.id).unwrap_or_default(),
                last_used: last_use.get(&row.id).copied(),
            };
            Ok((id, available))
        })
        .collect()
}

/// The words of a quote in every language.
pub(crate) fn read(
    connection: &mut SqliteConnection,
    of: &QuoteId,
) -> Result<Keyed<Template, Locale>, SaveError> {
    let of = of.to_string();
    let rows: Vec<(String, String)> = quote_texts::table
        .filter(quote_texts::quote.eq(&of))
        .order(quote_texts::place)
        .select((quote_texts::language, quote_texts::words))
        .load(connection)?;
    texts(&rows, ("quote", &of))
}

/// The few words of a quote for a title in every language.
pub(crate) fn read_short(
    connection: &mut SqliteConnection,
    of: &QuoteId,
) -> Result<Keyed<ShortQuote, Locale>, SaveError> {
    let of = of.to_string();
    let rows: Vec<(String, String)> = quote_texts::table
        .filter(quote_texts::quote.eq(&of))
        .filter(quote_texts::short.is_not_null())
        .order(quote_texts::place)
        .select((quote_texts::language, quote_texts::short.assume_not_null()))
        .load(connection)?;
    in_each_language(&rows, ("short quote", &of), |words| {
        ShortQuote::new(words).ok_or_else(|| bad(words, "short quote", &of))
    })
}

const fn voice_text(voice: Voice) -> &'static str {
    match voice {
        Voice::Winner => "winner",
        Voice::Loser => "loser",
        Voice::Teammate => "teammate",
        Voice::Player => "player",
        Voice::Talker => "talker",
        Voice::Target => "target",
    }
}

const fn nature_text(nature: Description) -> &'static str {
    match nature {
        Description::Ambitious => "ambitious",
        Description::EasyGoing => "easy_going",
        Description::Loyal => "loyal",
        Description::Restless => "restless",
        Description::HotHeaded => "hot_headed",
        Description::Calm => "calm",
        Description::HardWorking => "hard_working",
        Description::LaidBack => "laid_back",
        Description::Proud => "proud",
        Description::Modest => "modest",
        Description::TeamPlayer => "team_player",
        Description::Reserved => "reserved",
    }
}
