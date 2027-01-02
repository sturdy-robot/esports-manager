// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rows of the user's own career. They follow the rules of `rows`.

use std::collections::BTreeSet;

use app::{Now, SaveName, Seasons};
use diesel::prelude::*;
use diesel::sqlite::Sqlite;
use domain::{About, Background, BackgroundId, Coach, Country, Effect};

use crate::rows::{bad, id, name, pronouns_text, read_pronouns};
use crate::schema::{background_effects, backgrounds, career, coach, stamp};
use crate::{SaveError, Stamp};

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = backgrounds, check_for_backend(Sqlite))]
pub(crate) struct BackgroundRow {
    id: String,
    name: String,
    about: String,
}

impl BackgroundRow {
    /// The effects are not here, because each one has its own row.
    pub(crate) fn new(id: &BackgroundId, background: &Background) -> Self {
        let Background {
            name,
            about,
            effects: _,
        } = background;
        Self {
            id: id.to_string(),
            name: name.to_string(),
            about: about.to_string(),
        }
    }

    pub(crate) fn read(&self, effects: BTreeSet<Effect>) -> Result<Background, SaveError> {
        let of = &self.id;
        let about = About::new(&self.about);
        Ok(Background {
            name: name(&self.name, of)?,
            about: about.ok_or_else(|| bad(&self.about, "text", of))?,
            effects,
        })
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = background_effects, check_for_backend(Sqlite))]
pub(crate) struct EffectRow {
    background: String,
    effect: String,
}

const fn effect_text(effect: Effect) -> &'static str {
    match effect {
        Effect::CloseRivalRanges => "close_rival_ranges",
        Effect::CloseSoloQueueRanges => "close_solo_queue_ranges",
        Effect::MoreTrust => "more_trust",
        Effect::BetterFirstTalks => "better_first_talks",
        Effect::BetterTeamTalks => "better_team_talks",
        Effect::PatientBoard => "patient_board",
        Effect::GainFans => "gain_fans",
        Effect::LessTrust => "less_trust",
        Effect::LessTrustFromVeterans => "less_trust_from_veterans",
        Effect::FewerOffers => "fewer_offers",
        Effect::HarsherNews => "harsher_news",
        Effect::ImpatientBoard => "impatient_board",
        Effect::LoseFans => "lose_fans",
    }
}

impl EffectRow {
    pub(crate) fn new(background: &BackgroundId, effect: Effect) -> Self {
        Self {
            background: background.to_string(),
            effect: effect_text(effect).to_owned(),
        }
    }

    pub(crate) fn read(&self) -> Result<Effect, SaveError> {
        Effect::ALL
            .into_iter()
            .find(|effect| effect_text(*effect) == self.effect)
            .ok_or_else(|| bad(&self.effect, "effect", &self.background))
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = coach, check_for_backend(Sqlite))]
pub(crate) struct CoachRow {
    id: i32,
    name: String,
    pronouns: String,
    country: String,
    background: String,
}

impl CoachRow {
    pub(crate) fn new(coach: &Coach) -> Self {
        let Coach {
            name,
            pronouns,
            country,
            background,
        } = coach;
        Self {
            id: 1,
            name: name.to_string(),
            pronouns: pronouns_text(*pronouns).to_owned(),
            country: country.as_str().to_owned(),
            background: background.to_string(),
        }
    }

    pub(crate) fn read(&self) -> Result<Coach, SaveError> {
        let of = "the coach";
        let country = Country::new(&self.country);
        Ok(Coach {
            name: name(&self.name, of)?,
            pronouns: read_pronouns(&self.pronouns, of)?,
            country: country.ok_or_else(|| bad(&self.country, "country", of))?,
            background: id(&self.background, "background", of)?,
        })
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = stamp, check_for_backend(Sqlite))]
pub(crate) struct StampRow {
    id: i32,
    career: i64,
    seed: i64,
    made: i64,
    kind: String,
    name: Option<String>,
}

const FIRST_DAY: &str = "first_day";
pub(crate) const AUTOMATIC: &str = "automatic";
pub(crate) const NAMED: &str = "named";

impl StampRow {
    /// The save that a career begins with.
    pub(crate) fn first_day(stamp: Stamp) -> Self {
        let Stamp { career, seed, made } = stamp;
        Self {
            id: 1,
            career: career.cast_signed(),
            seed: seed.cast_signed(),
            made,
            kind: FIRST_DAY.to_owned(),
            name: None,
        }
    }

    pub(crate) const fn read(&self) -> Stamp {
        Stamp {
            career: self.career.cast_unsigned(),
            seed: self.seed.cast_unsigned(),
            made: self.made,
        }
    }

    pub(crate) fn save_name(&self) -> Result<SaveName, SaveError> {
        let of = "the save";
        match (self.kind.as_str(), &self.name) {
            (FIRST_DAY, None) => Ok(SaveName::FirstDay),
            (AUTOMATIC, None) => Ok(SaveName::Automatic),
            (NAMED, Some(text)) => Ok(SaveName::Own(name(text, of)?)),
            (kind, _) => Err(bad(kind, "kind", of)),
        }
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = career, check_for_backend(Sqlite))]
pub(crate) struct CareerRow {
    id: i32,
    first_season: String,
    today: String,
    team: String,
}

impl CareerRow {
    pub(crate) fn new(seasons: Seasons, now: &Now) -> Self {
        let Now { today, team } = now;
        Self {
            id: 1,
            first_season: seasons.first().to_string(),
            today: today.to_string(),
            team: team.to_string(),
        }
    }

    pub(crate) fn read(&self) -> Result<Now, SaveError> {
        let of = "the career";
        let today = self.today.parse();
        Ok(Now {
            today: today.map_err(|_| bad(&self.today, "day", of))?,
            team: id(&self.team, "team", of)?,
        })
    }
    pub(crate) fn seasons(&self) -> Result<Seasons, SaveError> {
        let first = self.first_season.parse();
        let first = first.map_err(|_| bad(&self.first_season, "day", "the first season"))?;
        Ok(Seasons::new(first))
    }
}
