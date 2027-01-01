// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A tournament with every kind of stage, source and side. As in the world, two
//! numbers next to each other are never the same.

use std::collections::BTreeMap;

use app::Svg;
use domain::{
    BestOf, Bracket, BracketMatch, Count, Entrants, Key, Keyed, Locale, Name, Places, Play,
    RoundRobin, Side, Split, Stage, Stages, TeamId, TeamList, Tournament, TournamentId, Weekday,
    Weekdays, WordGender,
};

fn key(text: &str) -> Key {
    Key::new(text).unwrap()
}

fn name(text: &str) -> Name {
    Name::new(text).unwrap()
}

fn count(number: i64) -> Count {
    Count::new(number).unwrap()
}

fn best_of(games: i64) -> BestOf {
    BestOf::new(games).unwrap()
}

fn places(stage: &str, from: i64, to: i64) -> Places {
    Places {
        stage: key(stage),
        from: count(from),
        to: count(to),
    }
}

/// The loser of the first match plays the winner again.
fn bracket(first: &str, second: &str) -> Play {
    let one = |date: &str, games, sides| BracketMatch {
        date: date.parse().unwrap(),
        best_of: best_of(games),
        sides,
    };
    let (seeds, again) = (
        (Side::Seed(count(1)), Side::Seed(count(2))),
        (Side::Winner(key("first")), Side::Loser(key("first"))),
    );
    Play::Bracket(Bracket {
        matches: Keyed::new(vec![
            (key("first"), one(first, 5, seeds)),
            (key("again"), one(second, 7, again)),
        ])
        .unwrap(),
        ranking: vec![Side::Winner(key("again")), Side::Loser(key("again"))],
    })
}

fn stages() -> Stages {
    let regular = RoundRobin {
        starts: "2027-01-16".parse().unwrap(),
        days: Weekdays::new(vec![Weekday::Saturday, Weekday::Sunday]).unwrap(),
        matches_a_day: count(2),
        times: count(4),
        best_of: best_of(3),
    };
    let stage = |text, entrants, play| {
        let stage = Stage {
            name: name(text),
            entrants,
            play,
        };
        (key(&text.to_lowercase()), stage)
    };
    let stages = vec![
        stage("Regular", Entrants::Everyone, Play::RoundRobin(regular)),
        stage(
            "Playoffs",
            Entrants::From(vec![places("regular", 1, 2)]),
            bracket("2027-02-06", "2027-02-07"),
        ),
        stage(
            "Finals",
            Entrants::From(vec![places("playoffs", 2, 2), places("regular", 1, 1)]),
            bracket("2027-02-13", "2027-02-14"),
        ),
    ];
    Stages::new(2, Keyed::new(stages).unwrap()).unwrap()
}

/// The league has a logo, and the event doesn't.
pub(crate) fn logos() -> BTreeMap<TournamentId, Svg> {
    let logo = Svg("<svg>cup</svg>".to_owned());
    BTreeMap::from([("tournament:league".parse().unwrap(), logo)])
}

pub(crate) fn both(ours: &TeamId, theirs: &TeamId) -> BTreeMap<TournamentId, Tournament> {
    let league = league([ours.clone(), theirs.clone()]);
    let event = event([theirs.clone(), ours.clone()]);
    BTreeMap::from([
        ("tournament:league".parse().unwrap(), league),
        ("tournament:event".parse().unwrap(), event),
    ])
}

/// A league with two splits, in an order that isn't alphabetical.
fn league(teams: [TeamId; 2]) -> Tournament {
    let split = |text: &str| {
        let split = Split {
            name: name(text),
            stages: stages(),
        };
        (key(&text.to_lowercase()), split)
    };
    Tournament {
        name: name("SML"),
        full_name: Some(name("Small League")),
        genders: [(Locale::new("pt-BR").unwrap(), WordGender::Feminine)]
            .into_iter()
            .collect(),
        region: Some("region:brazil".parse().unwrap()),
        teams: TeamList::new(teams.into()).unwrap(),
        splits: Keyed::new(vec![split("Winter"), split("Summer")]).unwrap(),
    }
}

/// An event that belongs to no region and has nothing it could leave out.
fn event(teams: [TeamId; 2]) -> Tournament {
    Tournament {
        name: name("Event"),
        full_name: None,
        genders: domain::WordGenders::default(),
        region: None,
        ..league(teams)
    }
}
