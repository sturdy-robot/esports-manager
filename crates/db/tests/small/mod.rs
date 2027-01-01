// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A small world where every value of a player is different, so two columns
//! that change places can't go unnoticed.

mod cup;
pub(crate) mod news;

use std::collections::BTreeMap;

use app::{CoachPicture, GenreContent, Image, ImageFormat, Now, PackageInfo, Svg, World};
use domain::{
    About, Background, Coach, Country, Effect, GeneralSkills, Language, LanguageLevel, Locale,
    Name, Person, PlayerId, Pronouns, Skill, StartDates, Tag, Team, TeamId, WordGender,
    WordGenders,
};
use moba::{Player, Role, Skills, Weights};

fn name(text: &str) -> Name {
    Name::new(text).unwrap()
}

fn background(text: &str) -> Background {
    Background {
        name: name(text),
        about: About::new(&format!("{text} for years.")).unwrap(),
        effects: Effect::ALL.into(),
    }
}

/// The user, whose background only a mod has.
pub(crate) fn coach() -> Coach {
    Coach {
        name: name("Rafa Moraes"),
        pronouns: Pronouns::She,
        country: Country::new("BR").unwrap(),
        background: "background:streamer".parse().unwrap(),
    }
}

pub(crate) fn drawn() -> CoachPicture {
    CoachPicture::Drawn("picture:silhouette_2".parse().unwrap())
}

pub(crate) fn now() -> Now {
    Now {
        today: "2026-11-16".parse().unwrap(),
        team: "team:us".parse().unwrap(),
    }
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
            // Not every player has one.
            full_name: languages.first().map(|_| name("Rafael Moraes")),
            born: "2006-03-14".parse().unwrap(),
            // Each player of the world has other pronouns.
            pronouns: match languages.len() {
                0 => Pronouns::They,
                _ => Pronouns::He,
            },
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

fn package(id: &str) -> PackageInfo {
    PackageInfo {
        id: id.parse().unwrap(),
        title: name("A world"),
        version: "1.2.3".parse().unwrap(),
        authors: Vec::new(),
        licence: name("CC-BY-4.0"),
    }
}

/// One in each format, for the first players. The last one has none.
fn pictures() -> BTreeMap<PlayerId, Image> {
    ["player:a", "player:b", "player:c"]
        .into_iter()
        .zip(ImageFormat::ALL)
        .map(|(id, format)| {
            let bytes = vec![0, 159, 146, 150];
            (id.parse().unwrap(), Image { format, bytes })
        })
        .collect()
}

/// Every gender for one team, and none for the others.
fn genders(tag: &str) -> WordGenders {
    let all = [
        ("de", WordGender::Neuter),
        ("es", WordGender::Masculine),
        ("pt-BR", WordGender::Feminine),
    ];
    let named = all.map(|(code, gender)| (Locale::new(code).unwrap(), gender));
    named.into_iter().filter(|_| tag == "US").collect()
}

/// One team with a logo and one without, and someone who has no team.
pub(crate) fn world() -> World {
    let [ours, theirs]: [TeamId; 2] = ["team:us", "team:them"].map(|id| id.parse().unwrap());
    let team = |text, tag| Team {
        name: name(text),
        tag: Tag::new(tag).unwrap(),
        region: "region:brazil".parse().unwrap(),
        colour: None,
        genders: genders(tag),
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
    World {
        packages: vec![package("package:base"), package("package:a_mod")],
        start: StartDates::new(season, roster).unwrap(),
        backgrounds: [
            ("background:analyst", "Analyst"),
            ("background:streamer", "Streamer"),
        ]
        .map(|(id, text)| (id.parse().unwrap(), background(text)))
        .into(),
        regions: BTreeMap::from([(
            "region:brazil".parse().unwrap(),
            domain::Region {
                name: name("Brazil"),
            },
        )]),
        teams: BTreeMap::from([
            (ours.clone(), team("Us", "US")),
            (theirs.clone(), team("Them", "THM")),
        ]),
        logos: BTreeMap::from([(ours.clone(), Svg("<svg/>".to_owned()))]),
        tournaments: cup::both(&ours, &theirs),
        tournament_logos: cup::logos(),
        pictures: pictures(),
        personalities: BTreeMap::new(),
        news: news::news(),
        genre: GenreContent::Moba(moba::Content {
            roles: BTreeMap::from([("role:mid".parse().unwrap(), role)]),
            players: players
                .into_iter()
                .map(|(id, player)| (id.parse().unwrap(), player))
                .collect(),
        }),
    }
}
