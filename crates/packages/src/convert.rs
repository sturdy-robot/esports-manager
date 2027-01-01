// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Turns what a file holds into what the game uses. Each conversion names every
//! field, so one that is read and then forgotten doesn't compile (ADR 0003).

use std::collections::BTreeMap;

use app::{BadPicture, Image, ImageFormat, PackageId, PackageInfo, Reason, Svg, Version};
use domain::{
    Effect, GeneralSkills, LanguageLevel, Person, Personality, Pronouns, StartDates, WordGender,
    WordGenders,
};

use crate::checked::{Checked, UniqueMap};
use crate::picture::{Picture, Pictures};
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

/// A picture that a file names. It has no value if it has a problem of its own.
fn find<'a>(pictures: &'a Pictures, path: &str) -> Result<Option<&'a Picture>, Reason> {
    let found = pictures.get(path).map(Option::as_ref);
    found.ok_or_else(|| Reason::Picture(BadPicture::Missing(path.to_owned())))
}

/// The logo in the file with this path.
pub(crate) fn logo(path: Option<String>, pictures: &Pictures) -> Result<Option<Svg>, Reason> {
    let Some(path) = path else {
        return Ok(None);
    };
    let not_svg = || Reason::Picture(BadPicture::LogoNotSvg(path.clone()));
    shapes(&path, pictures, not_svg)
}

/// The SVG picture in the file with this path. One of pixels is a problem.
pub(crate) fn shapes(
    path: &str,
    pictures: &Pictures,
    problem: impl Fn() -> Reason,
) -> Result<Option<Svg>, Reason> {
    match find(pictures, path)? {
        Some(Picture::Shapes(shapes)) => Ok(Some(shapes.clone())),
        Some(Picture::Pixels(_)) => Err(problem()),
        None => Ok(None),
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
        colour,
        gender,
    } = team;
    let logo = self::logo(logo, pictures)?;
    let team = domain::Team {
        name,
        tag,
        region,
        colour: colour.map(|Checked(colour)| colour),
        genders: genders(gender),
    };
    Ok((team, logo))
}

/// The gender of a name in each language. It can have none.
pub(crate) fn genders(written: Option<raw::Genders>) -> WordGenders {
    let gender = |gender| match gender {
        raw::WordGender::Masculine => WordGender::Masculine,
        raw::WordGender::Feminine => WordGender::Feminine,
        raw::WordGender::Neuter => WordGender::Neuter,
    };
    written
        .into_iter()
        .flat_map(|UniqueMap(genders)| genders)
        .map(|(Checked(language), written)| (language, gender(written)))
        .collect()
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

/// A player, and their picture if they have one.
pub(crate) fn player(
    player: raw::Player,
    pictures: &Pictures,
) -> Result<(moba::Player, PlayerExtras), Reason> {
    let raw::Player {
        nickname: Checked(nickname),
        full_name,
        born: Checked(born),
        picture,
        pronouns: written_pronouns,
        country: Checked(country),
        languages: UniqueMap(languages),
        team,
        role: Checked(role),
        skills: written,
        personality: written_personality,
    } = player;
    let languages = languages
        .into_iter()
        .map(|(Checked(language), level)| (language, language_level(level)))
        .collect();
    let picture = match picture {
        Some(path) => find(pictures, &path)?.map(image),
        None => None,
    };
    let player = moba::Player {
        person: Person {
            nickname,
            full_name: full_name.map(|Checked(name)| name),
            born,
            pronouns: written_pronouns.map_or_default(pronouns),
            country,
            languages,
        },
        team: team.map(|Checked(team)| team),
        role,
        skills: skills(written, |Checked(skill)| skill),
    };
    let extras = PlayerExtras {
        picture,
        personality: written_personality.as_ref().map(personality),
    };
    Ok((player, extras))
}

/// What a package can say about a player, and doesn't have to.
pub(crate) struct PlayerExtras {
    pub(crate) picture: Option<Image>,
    pub(crate) personality: Option<Personality>,
}

fn personality(personality: &raw::Personality) -> Personality {
    let raw::Personality {
        ambition: Checked(ambition),
        loyalty: Checked(loyalty),
        temper: Checked(temper),
        work_ethic: Checked(work_ethic),
        ego: Checked(ego),
        sociability: Checked(sociability),
    } = personality;
    Personality {
        ambition: *ambition,
        loyalty: *loyalty,
        temper: *temper,
        work_ethic: *work_ethic,
        ego: *ego,
        sociability: *sociability,
    }
}

fn image(picture: &Picture) -> Image {
    match picture {
        Picture::Shapes(Svg(text)) => Image {
            format: ImageFormat::Svg,
            bytes: text.clone().into_bytes(),
        },
        Picture::Pixels(image) => image.clone(),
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
