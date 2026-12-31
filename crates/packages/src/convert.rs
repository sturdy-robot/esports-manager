// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Turns what a file holds into what the game uses. Each conversion names every
//! field, so one that is read and then forgotten doesn't compile (ADR 0003).

use std::collections::BTreeMap;

use app::{PackageId, PackageInfo, Reason, Svg, Version};
use domain::{Effect, GeneralSkills, LanguageLevel, Person, Pronouns, StartDates};

use crate::checked::{Checked, UniqueMap};
use crate::picture::Pictures;
use crate::raw;

pub(crate) struct Manifest {
    /// The oldest version of each package it needs.
    pub(crate) needs: BTreeMap<PackageId, Version>,
    pub(crate) start: Option<StartDates>,
    /// What people see of it.
    pub(crate) info: PackageInfo,
}

pub(crate) fn manifest(manifest: raw::Manifest) -> Manifest {
    let raw::Manifest {
        format: _,
        id: Checked(id),
        title: Checked(title),
        version: Checked(version),
        authors,
        licence: Checked(licence),
        // A second genre must decide here what a world can mix.
        genre: raw::Genre::Moba,
        needs,
        start,
    } = manifest;
    let info = PackageInfo {
        id,
        title,
        version,
        authors: authors.into_iter().map(|Checked(author)| author).collect(),
        licence,
    };
    let needs = needs
        .into_iter()
        .flat_map(|UniqueMap(needs)| needs)
        .map(|(Checked(id), Checked(oldest))| (id, oldest))
        .collect();
    Manifest {
        needs,
        start: start.map(|Checked(start)| start),
        info,
    }
}

pub(crate) fn region(region: raw::Region) -> domain::Region {
    let raw::Region {
        name: Checked(name),
    } = region;
    domain::Region { name }
}

pub(crate) fn background(background: raw::Background) -> domain::Background {
    let raw::Background {
        name: Checked(name),
        about: Checked(about),
        effects,
    } = background;
    domain::Background {
        name,
        about,
        effects: effects.into_iter().flatten().map(effect).collect(),
    }
}

const fn effect(effect: raw::Effect) -> Effect {
    match effect {
        raw::Effect::CloseRivalRanges => Effect::CloseRivalRanges,
        raw::Effect::CloseSoloQueueRanges => Effect::CloseSoloQueueRanges,
        raw::Effect::MoreTrust => Effect::MoreTrust,
        raw::Effect::BetterFirstTalks => Effect::BetterFirstTalks,
        raw::Effect::BetterTeamTalks => Effect::BetterTeamTalks,
        raw::Effect::PatientBoard => Effect::PatientBoard,
        raw::Effect::GainFans => Effect::GainFans,
        raw::Effect::LessTrust => Effect::LessTrust,
        raw::Effect::LessTrustFromVeterans => Effect::LessTrustFromVeterans,
        raw::Effect::FewerOffers => Effect::FewerOffers,
        raw::Effect::HarsherNews => Effect::HarsherNews,
        raw::Effect::ImpatientBoard => Effect::ImpatientBoard,
        raw::Effect::LoseFans => Effect::LoseFans,
    }
}

/// A team, and its logo if it has one.
pub(crate) fn team(
    team: raw::Team,
    pictures: &Pictures,
) -> Result<(domain::Team, Option<Svg>), Reason> {
    let raw::Team {
        name: Checked(name),
        tag: Checked(tag),
        logo,
        region: Checked(region),
    } = team;
    let logo = match logo {
        Some(path) => pictures
            .get(&path)
            .ok_or(Reason::NoSuchPicture(path))?
            .clone(),
        None => None,
    };
    Ok((domain::Team { name, tag, region }, logo))
}

pub(crate) fn role(role: raw::Role) -> Result<moba::Role, Reason> {
    let raw::Role {
        name: Checked(name),
        place,
        weights,
    } = role;
    let weights = skills(weights, Option::unwrap_or_default);
    Ok(moba::Role {
        name,
        place,
        weights: moba::Weights::new(weights).ok_or(Reason::NoWeights)?,
    })
}

pub(crate) fn player(player: raw::Player) -> moba::Player {
    let raw::Player {
        nickname: Checked(nickname),
        born: Checked(born),
        pronouns: written_pronouns,
        country: Checked(country),
        languages: UniqueMap(languages),
        team,
        role: Checked(role),
        skills: written,
    } = player;
    let languages = languages
        .into_iter()
        .map(|(Checked(language), level)| (language, language_level(level)))
        .collect();
    moba::Player {
        person: Person {
            nickname,
            born,
            pronouns: written_pronouns.map_or_default(pronouns),
            country,
            languages,
        },
        team: team.map(|Checked(team)| team),
        role,
        skills: skills(written, |Checked(skill)| skill),
    }
}

fn pronouns(pronouns: raw::Pronouns) -> Pronouns {
    match pronouns {
        raw::Pronouns::She => Pronouns::She,
        raw::Pronouns::He => Pronouns::He,
        raw::Pronouns::They => Pronouns::They,
    }
}

fn language_level(level: raw::LanguageLevel) -> LanguageLevel {
    match level {
        raw::LanguageLevel::VeryBasic => LanguageLevel::VeryBasic,
        raw::LanguageLevel::Basic => LanguageLevel::Basic,
        raw::LanguageLevel::Good => LanguageLevel::Good,
        raw::LanguageLevel::Fluent => LanguageLevel::Fluent,
        raw::LanguageLevel::Native => LanguageLevel::Native,
    }
}

fn skills<T, U>(skills: raw::Skills<T>, convert: impl Fn(T) -> U) -> moba::Skills<U> {
    let raw::Skills {
        mentality,
        focus,
        tilt_resistance,
        communication,
        laning,
        farming,
        reflexes,
        accuracy,
        kiting,
        positioning,
        improvisation,
        support,
        objective_control,
        game_sense,
    } = skills;
    moba::Skills {
        general: GeneralSkills {
            mentality: convert(mentality),
            focus: convert(focus),
            tilt_resistance: convert(tilt_resistance),
            communication: convert(communication),
        },
        laning: convert(laning),
        farming: convert(farming),
        reflexes: convert(reflexes),
        accuracy: convert(accuracy),
        kiting: convert(kiting),
        positioning: convert(positioning),
        improvisation: convert(improvisation),
        support: convert(support),
        objective_control: convert(objective_control),
        game_sense: convert(game_sense),
    }
}
