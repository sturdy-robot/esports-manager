// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What each file can hold. The doc comments are the modders' reference.

use app::PackageId;
use domain::{Country, Date, Language, Name, Skill, Tag, TeamId};
use moba::RoleId;
use serde::Deserialize;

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
    /// The package's own version, such as `"1.2"`.
    pub(crate) version: Checked<Name>,
    /// Everyone who made it.
    pub(crate) authors: Vec<Checked<Name>>,
    /// An SPDX licence, such as `"CC-BY-4.0"`.
    pub(crate) licence: Checked<Name>,
    /// The genre it is for.
    pub(crate) genre: Genre,
    /// The packages that must come before it.
    #[serde(default)]
    pub(crate) needs: Vec<Checked<PackageId>>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) enum Genre {
    Moba,
}

/// `teams/<id>.ron`: an esports team.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Team {
    /// The full name.
    pub(crate) name: Checked<Name>,
    /// Two to four capital letters or digits.
    pub(crate) tag: Checked<Tag>,
}

/// `roles/<id>.ron`: a job in the line-up.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Role {
    /// Its place in the line-up. The lowest comes first.
    pub(crate) place: u8,
    /// How much each skill counts in the OVR. One that isn't here doesn't count.
    pub(crate) weights: Skills<Option<u8>>,
}

/// `players/<id>.ron`: a professional player.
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
