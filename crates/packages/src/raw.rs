// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What each file can hold. The doc comments are the modders' reference.

use std::fmt;

use app::{PackageId, Version};
use domain::{Country, Date, Language, Name, Skill, Tag, TeamId};
use moba::RoleId;
use ron::value::RawValue;
use serde::Deserialize;
use serde::de::{Deserializer, MapAccess, Visitor};

use crate::checked::{Checked, UniqueMap};

/// Only the version of the format, which decides how to read the rest.
#[derive(Debug, Deserialize)]
#[serde(rename = "Manifest")]
pub(crate) struct ManifestFormat {
    pub(crate) format: u32,
}

/// Only the id, for a manifest with a problem somewhere else.
#[derive(Debug, Deserialize)]
#[serde(rename = "Manifest")]
pub(crate) struct ManifestId {
    pub(crate) id: Checked<PackageId>,
}

/// `manifest.ron`: what the package is.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Manifest {
    /// The version of the package format. It is 1.
    #[expect(dead_code, reason = "`ManifestFormat` reads it first")]
    pub(crate) format: u32,
    /// The package's id, such as `"package:base"`.
    pub(crate) id: Checked<PackageId>,
    /// The name people see.
    pub(crate) title: Checked<Name>,
    /// The package's own version, such as `"1.2.0"`.
    pub(crate) version: Checked<Version>,
    /// Everyone who made it.
    pub(crate) authors: Vec<Checked<Name>>,
    /// An SPDX licence, such as `"CC-BY-4.0"`.
    pub(crate) licence: Checked<Name>,
    /// The genre it is for.
    pub(crate) genre: Genre,
    /// The packages that must come before it, with the oldest version that
    /// works, such as `{"package:base": "1.2.0"}`.
    pub(crate) needs: Option<UniqueMap<Checked<PackageId>, Checked<Version>>>,
}

/// Any other `.ron` file: lists of things. Leave out the lists it doesn't use.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct File<'a> {
    #[serde(borrow, default)]
    pub(crate) teams: Things<'a>,
    #[serde(borrow, default)]
    pub(crate) roles: Things<'a>,
    #[serde(borrow, default)]
    pub(crate) players: Things<'a>,
}

/// Each id, and the thing it names. Nobody has read them yet.
#[derive(Debug, Default)]
pub(crate) struct Things<'a>(pub(crate) Vec<(&'a RawValue, &'a RawValue)>);

impl<'file: 'a, 'a> Deserialize<'file> for Things<'a> {
    fn deserialize<D: Deserializer<'file>>(reader: D) -> Result<Self, D::Error> {
        reader.deserialize_map(ThingsVisitor)
    }
}

struct ThingsVisitor;

impl<'a> Visitor<'a> for ThingsVisitor {
    type Value = Things<'a>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a map")
    }

    fn visit_map<A: MapAccess<'a>>(self, mut pairs: A) -> Result<Things<'a>, A::Error> {
        let mut things = Vec::new();
        while let Some(pair) = pairs.next_entry()? {
            things.push(pair);
        }
        Ok(Things(things))
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) enum Genre {
    Moba,
}

/// In `teams`: an esports team.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Team {
    /// The full name.
    pub(crate) name: Checked<Name>,
    /// Two to four capital letters or digits.
    pub(crate) tag: Checked<Tag>,
}

/// In `roles`: a job in the line-up.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Role {
    /// The name people see. The game has its own, in every language, for
    /// `role:top`, `role:jungle`, `role:mid`, `role:bot` and `role:support`.
    pub(crate) name: Checked<Name>,
    /// Its place in the line-up. The lowest comes first.
    pub(crate) place: u8,
    /// How much each skill counts in the OVR. One that isn't here doesn't count.
    pub(crate) weights: Skills<Option<u8>>,
}

/// In `players`: a professional player.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Player {
    /// The name everyone knows them by.
    pub(crate) nickname: Checked<Name>,
    /// Their birth date, as `"2006-03-14"`.
    pub(crate) born: Checked<Date>,
    /// The country they represent, such as `"BR"`.
    pub(crate) country: Checked<Country>,
    /// The languages they speak, such as `{"pt": Native}`.
    pub(crate) languages: UniqueMap<Checked<Language>, LanguageLevel>,
    /// Their team. Leave it out for a free agent.
    pub(crate) team: Option<Checked<TeamId>>,
    /// The role they play.
    pub(crate) role: Checked<RoleId>,
    /// Every skill, from 1 to 99.
    pub(crate) skills: Skills<Checked<Skill>>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) enum LanguageLevel {
    VeryBasic,
    Basic,
    Good,
    Fluent,
    Native,
}

/// One value for each skill. Serde lets a field be left out only when `T` is an `Option`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Skills<T> {
    pub(crate) mentality: T,
    pub(crate) focus: T,
    pub(crate) tilt_resistance: T,
    pub(crate) communication: T,
    pub(crate) laning: T,
    pub(crate) farming: T,
    pub(crate) reflexes: T,
    pub(crate) accuracy: T,
    pub(crate) kiting: T,
    pub(crate) positioning: T,
    pub(crate) improvisation: T,
    pub(crate) support: T,
    pub(crate) objective_control: T,
    pub(crate) game_sense: T,
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde::de::value::{Error, StrDeserializer};

    use super::Things;

    #[test]
    fn things_say_what_they_should_be() {
        let read = Things::deserialize(StrDeserializer::<Error>::new("x"));
        assert!(read.unwrap_err().to_string().contains("a map"));
    }
}
