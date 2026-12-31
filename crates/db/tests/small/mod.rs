// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A small world where every value of a player is different, so two columns
//! that change places can't go unnoticed.

use std::collections::BTreeMap;

use app::{GenreContent, PackageInfo, Svg, World};
use domain::{
    Country, GeneralSkills, Language, LanguageLevel, Name, Person, Skill, StartDates, Tag, Team,
    TeamId,
};
use moba::{Player, Role, Skills, Weights};

fn name(text: &str) -> Name {
    Name::new(text).unwrap()
}

/// A different number for each skill, from `first` up.
fn numbers<T>(first: u8, make: impl Fn(u8) -> T) -> Skills<T> {
    Skills {
        general: GeneralSkills {
            mentality: make(first),
            focus: make(first + 1),
            tilt_resistance: make(first + 2),
            communication: make(first + 3),
        },
        laning: make(first + 4),
        farming: make(first + 5),
        reflexes: make(first + 6),
        accuracy: make(first + 7),
        kiting: make(first + 8),
        positioning: make(first + 9),
        improvisation: make(first + 10),
        support: make(first + 11),
        objective_control: make(first + 12),
        game_sense: make(first + 13),
    }
}

fn player(team: Option<TeamId>, first: u8, languages: &[(&str, LanguageLevel)]) -> Player {
    Player {
        person: Person {
            nickname: name("Pavio"),
            born: "2006-03-14".parse().unwrap(),
            country: Country::new("BR").unwrap(),
            languages: languages
                .iter()
                .map(|(code, level)| (Language::new(code).unwrap(), *level))
                .collect(),
        },
        team,
        role: "role:mid".parse().unwrap(),
        skills: numbers(first, |number| Skill::new(i64::from(number)).unwrap()),
    }
}

/// One team with a logo and one without, and someone who has no team.
pub(crate) fn world() -> World {
    let [ours, theirs]: [TeamId; 2] = ["team:us", "team:them"].map(|id| id.parse().unwrap());
    let team = |text, tag| Team {
        name: name(text),
        tag: Tag::new(tag).unwrap(),
        region: "region:brazil".parse().unwrap(),
    };
    let role = Role {
        name: name("Mid"),
        place: 3,
        weights: Weights::new(numbers(1, |number| number)).unwrap(),
    };
    let every_level = [
        ("en", LanguageLevel::VeryBasic),
        ("es", LanguageLevel::Basic),
        ("ko", LanguageLevel::Good),
        ("zh", LanguageLevel::Fluent),
        ("pt", LanguageLevel::Native),
    ];
    let players = [
        ("player:a", player(Some(ours.clone()), 10, &every_level)),
        ("player:b", player(Some(ours.clone()), 85, &[])),
        ("player:c", player(Some(theirs.clone()), 40, &every_level)),
        ("player:d", player(None, 60, &every_level)),
    ];
    let [season, roster] = ["2027-01-04", "2026-11-16"].map(|day| day.parse().unwrap());
    let package = |id: &str| PackageInfo {
        id: id.parse().unwrap(),
        title: name("A world"),
        version: "1.2.3".parse().unwrap(),
        authors: Vec::new(),
        licence: name("CC-BY-4.0"),
    };
    World {
        packages: vec![package("package:base"), package("package:a_mod")],
        start: StartDates::new(season, roster).unwrap(),
        backgrounds: BTreeMap::new(),
        regions: BTreeMap::from([(
            "region:brazil".parse().unwrap(),
            domain::Region {
                name: name("Brazil"),
            },
        )]),
        teams: BTreeMap::from([
            (ours.clone(), team("Us", "US")),
            (theirs, team("Them", "THM")),
        ]),
        logos: BTreeMap::from([(ours, Svg("<svg/>".to_owned()))]),
        genre: GenreContent::Moba(moba::Content {
            roles: BTreeMap::from([("role:mid".parse().unwrap(), role)]),
            players: players
                .into_iter()
                .map(|(id, player)| (id.parse().unwrap(), player))
                .collect(),
        }),
    }
}
