// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rows that every genre has, and how they become game types. A value that
//! the game never writes is an error. It is never changed into a good one.

use std::collections::BTreeMap;

use app::{PackageInfo, SavedPackage, Svg};
use diesel::prelude::*;
use diesel::sqlite::Sqlite;
use domain::{
    Colour, Country, Id, Kind, Language, LanguageLevel, Name, Person, PlayerId, Pronouns, Region,
    RegionId, Tag, Team, TeamId, WordGenders,
};

use crate::SaveError;
use crate::schema::{packages, player_languages, players, regions, teams};

/// A value that can't be `what` of a thing.
pub(crate) fn bad(value: &(impl ToString + ?Sized), what: &'static str, of: &str) -> SaveError {
    SaveError::BadValue {
        value: value.to_string(),
        what,
        of: of.to_owned(),
    }
}

pub(crate) fn id<K: Kind>(text: &str, what: &'static str, of: &str) -> Result<Id<K>, SaveError> {
    text.parse().map_err(|_| bad(text, what, of))
}

pub(crate) fn name(text: &str, of: &str) -> Result<Name, SaveError> {
    Name::new(text).ok_or_else(|| bad(text, "name", of))
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = packages, check_for_backend(Sqlite))]
pub(crate) struct PackageRow {
    place: i32,
    id: String,
    title: String,
    version: String,
}

impl PackageRow {
    pub(crate) fn new(place: i32, package: &PackageInfo) -> Self {
        let PackageInfo {
            id,
            title,
            version,
            authors: _,
            licence: _,
        } = package;
        Self {
            place,
            id: id.to_string(),
            title: title.to_string(),
            version: version.to_string(),
        }
    }

    pub(crate) fn read(&self) -> Result<SavedPackage, SaveError> {
        let of = &self.id;
        let version = self.version.parse();
        Ok(SavedPackage {
            id: id(&self.id, "package", "the world")?,
            title: name(&self.title, of)?,
            version: version.map_err(|_| bad(&self.version, "version", of))?,
        })
    }
}

#[derive(Insertable)]
#[diesel(table_name = regions)]
pub(crate) struct RegionRow {
    id: String,
    name: String,
}

impl RegionRow {
    pub(crate) fn new(id: &RegionId, region: &Region) -> Self {
        let Region { name } = region;
        Self {
            id: id.to_string(),
            name: name.to_string(),
        }
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = teams, check_for_backend(Sqlite))]
pub(crate) struct TeamRow {
    id: String,
    name: String,
    tag: String,
    region: String,
    logo: Option<String>,
    colour: Option<String>,
}

impl TeamRow {
    /// The genders of its name are not here, because each has its own row.
    pub(crate) fn new(id: &TeamId, team: &Team, logo: Option<&Svg>) -> Self {
        let Team {
            name,
            tag,
            region,
            colour,
            genders: _,
        } = team;
        Self {
            id: id.to_string(),
            name: name.to_string(),
            tag: tag.as_str().to_owned(),
            region: region.to_string(),
            logo: logo.map(|Svg(text)| text.clone()),
            colour: colour.as_ref().map(|colour| colour.as_str().to_owned()),
        }
    }

    pub(crate) fn read(self, genders: WordGenders) -> Result<(Team, Option<Svg>), SaveError> {
        let of = &self.id;
        let team = Team {
            name: name(&self.name, of)?,
            tag: Tag::new(&self.tag).ok_or_else(|| bad(&self.tag, "tag", of))?,
            region: id(&self.region, "region", of)?,
            colour: self
                .colour
                .as_deref()
                .map(|text| Colour::new(text).ok_or_else(|| bad(text, "colour", of)))
                .transpose()?,
            genders,
        };
        Ok((team, self.logo.map(Svg)))
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = players, check_for_backend(Sqlite))]
pub(crate) struct PlayerRow {
    pub(crate) id: String,
    nickname: String,
    full_name: Option<String>,
    born: String,
    pronouns: String,
    country: String,
    team: Option<String>,
}

impl PlayerRow {
    /// The languages are not here, because each one has its own row.
    pub(crate) fn new(id: &PlayerId, person: &Person, team: Option<&TeamId>) -> Self {
        let Person {
            nickname,
            full_name,
            born,
            pronouns,
            country,
            languages: _,
        } = person;
        Self {
            id: id.to_string(),
            nickname: nickname.to_string(),
            full_name: full_name.as_ref().map(ToString::to_string),
            born: born.to_string(),
            pronouns: pronouns_text(*pronouns).to_owned(),
            country: country.as_str().to_owned(),
            team: team.map(ToString::to_string),
        }
    }

    pub(crate) fn read(
        &self,
        languages: BTreeMap<Language, LanguageLevel>,
    ) -> Result<(PlayerId, Person, Option<TeamId>), SaveError> {
        let of = &self.id;
        let born = self.born.parse();
        let full_name = self.full_name.as_ref().map(|full| name(full, of));
        let person = Person {
            nickname: name(&self.nickname, of)?,
            full_name: full_name.transpose()?,
            born: born.map_err(|_| bad(&self.born, "birth date", of))?,
            pronouns: read_pronouns(&self.pronouns, of)?,
            country: Country::new(&self.country)
                .ok_or_else(|| bad(&self.country, "country", of))?,
            languages,
        };
        let team = self.team.as_ref().map(|team| id(team, "team", of));
        Ok((id(of, "id", of)?, person, team.transpose()?))
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = player_languages, check_for_backend(Sqlite))]
pub(crate) struct LanguageRow {
    pub(crate) player: String,
    language: String,
    level: String,
}

pub(crate) const fn pronouns_text(pronouns: Pronouns) -> &'static str {
    match pronouns {
        Pronouns::She => "she",
        Pronouns::He => "he",
        Pronouns::They => "they",
    }
}

pub(crate) fn read_pronouns(text: &str, of: &str) -> Result<Pronouns, SaveError> {
    [Pronouns::She, Pronouns::He, Pronouns::They]
        .into_iter()
        .find(|pronouns| pronouns_text(*pronouns) == text)
        .ok_or_else(|| bad(text, "pronouns", of))
}

const LEVELS: [LanguageLevel; 5] = [
    LanguageLevel::VeryBasic,
    LanguageLevel::Basic,
    LanguageLevel::Good,
    LanguageLevel::Fluent,
    LanguageLevel::Native,
];

const fn level_text(level: LanguageLevel) -> &'static str {
    match level {
        LanguageLevel::VeryBasic => "very_basic",
        LanguageLevel::Basic => "basic",
        LanguageLevel::Good => "good",
        LanguageLevel::Fluent => "fluent",
        LanguageLevel::Native => "native",
    }
}

impl LanguageRow {
    pub(crate) fn new(player: &str, language: &Language, level: LanguageLevel) -> Self {
        Self {
            player: player.to_owned(),
            language: language.as_str().to_owned(),
            level: level_text(level).to_owned(),
        }
    }

    pub(crate) fn read(&self) -> Result<(Language, LanguageLevel), SaveError> {
        let of = &self.player;
        let language = Language::new(&self.language);
        let level = LEVELS
            .into_iter()
            .find(|level| level_text(*level) == self.level);
        Ok((
            language.ok_or_else(|| bad(&self.language, "language", of))?,
            level.ok_or_else(|| bad(&self.level, "language level", of))?,
        ))
    }
}
