// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What each file can hold. The doc comments are the modders' reference.

use std::fmt;

use app::{PackageId, Version};
use domain::{About, Country, Date, Language, Name, RegionId, Skill, StartDates, Tag, TeamId};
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
    /// When a career starts. The last package that has it counts, and at least
    /// one must.
    pub(crate) start: Option<Checked<StartDates>>,
}

/// In `start`: the two days that a new game offers.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Start {
    /// The day for those who want to play soon, such as `"2027-01-04"`.
    pub(crate) season: Checked<Date>,
    /// The day the transfer window opens, such as `"2026-11-16"`. It comes first.
    pub(crate) roster: Checked<Date>,
}

/// The part that is wrong when the two don't fit.
impl fmt::Display for Start {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.roster.0.fmt(formatter)
    }
}

/// Any other `.ron` file: lists of things. Leave out the lists it doesn't use.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct File<'a> {
    #[serde(borrow, default)]
    pub(crate) regions: Things<'a>,
    #[serde(borrow, default)]
    pub(crate) teams: Things<'a>,
    #[serde(borrow, default)]
    pub(crate) roles: Things<'a>,
    #[serde(borrow, default)]
    pub(crate) players: Things<'a>,
    #[serde(borrow, default)]
    pub(crate) backgrounds: Things<'a>,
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

/// In `regions`: a part of the world with its own teams.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Region {
    /// The name people see. The game has its own, in every language, for
    /// `region:brazil`, `region:china`, `region:europe`, `region:korea` and
    /// `region:north_america`.
    pub(crate) name: Checked<Name>,
}

/// In `backgrounds`: what the user's coach did before their first job.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Background {
    /// The name people see. The game has its own texts, in every language, for
    /// the backgrounds of the base world.
    pub(crate) name: Checked<Name>,
    /// What it means for a new coach, in a sentence or two.
    pub(crate) about: Checked<About>,
    /// What it changes in a career, such as `[CloseRivalRanges]`.
    pub(crate) effects: Option<Vec<Effect>>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) enum Effect {
    CloseRivalRanges,
    CloseSoloQueueRanges,
    MoreTrust,
    BetterFirstTalks,
    BetterTeamTalks,
    PatientBoard,
    GainFans,
    LessTrust,
    LessTrustFromVeterans,
    FewerOffers,
    HarsherNews,
    ImpatientBoard,
    LoseFans,
}

/// In `teams`: an esports team.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Team {
    /// The full name.
    pub(crate) name: Checked<Name>,
    /// Two to four capital letters or digits.
    pub(crate) tag: Checked<Tag>,
    /// Its logo: an SVG file of the same package, by its path from the package's
    /// folder, such as `"teams/jacare.svg"`. A square one looks best.
    pub(crate) logo: Option<String>,
    /// Where it plays, such as `"region:brazil"`.
    pub(crate) region: Checked<RegionId>,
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
    /// Their given name and surname, such as `"Rafael Moraes"`.
    pub(crate) full_name: Option<Checked<Name>>,
    /// Their birth date, as `"2006-03-14"`.
    pub(crate) born: Checked<Date>,
    /// Their picture: an SVG, PNG, JPEG or WebP file of the same package, by its
    /// path from the package's folder, such as `"players/pavio.webp"`.
    pub(crate) picture: Option<String>,
    /// How people refer to them. Without it, texts avoid words with a gender.
    pub(crate) pronouns: Option<Pronouns>,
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
pub(crate) enum Pronouns {
    She,
    He,
    They,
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
