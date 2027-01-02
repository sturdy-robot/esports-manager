// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A small world for tests: a strong team, a weak one and one without players.

pub(crate) mod career;
pub(crate) mod played_cup;
mod tournaments;

use std::collections::BTreeMap;

use domain::{
    About, Background, Country, Effect, Name, Person, Pronouns, Region, Skill, StartDates, Tag,
    Team,
};
use moba::{Content, Player, Role, Skills, Weights};

use crate::{GenreContent, News, PackageInfo, World};

pub(crate) use tournaments::{
    bracket, cup, event, key, knockout, league, part, play_in, second_chance, stage, third_chance,
};

fn name(text: &str) -> Name {
    Name::new(text).unwrap()
}

/// Someone who plays mid, and is as good as `skill` at everything.
pub(crate) fn player(nickname: &str, born: &str, team: &str, skill: i64) -> Player {
    Player {
        person: Person {
            nickname: name(nickname),
            full_name: None,
            born: born.parse().unwrap(),
            pronouns: Pronouns::They,
            country: Country::new("BR").unwrap(),
            languages: BTreeMap::new(),
        },
        team: Some(team.parse().unwrap()),
        role: "role:mid".parse().unwrap(),
        skills: Skills::all(Skill::new(skill).unwrap()),
    }
}

/// These players, and mid as the only role. Every skill counts the same in it.
pub(crate) fn content<const COUNT: usize>(players: [(&str, Player); COUNT]) -> Content {
    let mid = Role {
        name: name("Mid"),
        place: 1,
        weights: Weights::new(Skills::all(1)).unwrap(),
    };
    Content {
        roles: BTreeMap::from([("role:mid".parse().unwrap(), mid)]),
        players: players
            .map(|(id, player)| (id.parse().unwrap(), player))
            .into(),
    }
}

fn team(text: &str) -> Team {
    Team {
        name: name(text),
        tag: Tag::new("TM").unwrap(),
        region: "region:brazil".parse().unwrap(),
        colour: None,
        genders: domain::WordGenders::default(),
    }
}

pub(crate) fn world() -> World {
    let [season, roster] = ["2027-01-04", "2026-11-16"].map(|day| day.parse().unwrap());
    let analyst = Background {
        name: name("Analyst"),
        about: About::new("Known by coaches.").unwrap(),
        effects: [Effect::CloseRivalRanges, Effect::LessTrust].into(),
    };
    let package = PackageInfo {
        id: "package:base".parse().unwrap(),
        title: name("A world"),
        version: "1.0.0".parse().unwrap(),
        authors: Vec::new(),
        licence: name("CC-BY-4.0"),
    };
    let players = [
        ("player:ana", player("Ana", "2006-03-14", "team:strong", 80)),
        ("player:bia", player("Bia", "2003-03-14", "team:strong", 50)),
        ("player:caio", player("Caio", "2004-03-14", "team:weak", 60)),
    ];
    World {
        packages: vec![package],
        start: StartDates::new(season, roster).unwrap(),
        backgrounds: BTreeMap::from([("background:analyst".parse().unwrap(), analyst)]),
        regions: [("region:brazil", "Brazil"), ("region:moon", "The Moon")]
            .map(|(id, text)| (id.parse().unwrap(), Region { name: name(text) }))
            .into(),
        teams: [
            ("team:empty", "Empty"),
            ("team:strong", "Strong"),
            ("team:weak", "Weak"),
        ]
        .map(|(id, text)| (id.parse().unwrap(), team(text)))
        .into(),
        logos: BTreeMap::new(),
        tournaments: BTreeMap::new(),
        tournament_logos: BTreeMap::new(),
        pictures: BTreeMap::new(),
        personalities: BTreeMap::new(),
        news: News::default(),
        genre: GenreContent::Moba(content(players)),
    }
}
