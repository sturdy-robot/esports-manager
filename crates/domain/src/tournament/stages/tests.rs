// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use jiff::civil::{Weekday, date};

use super::{BadStage, Entrants, Places, Play, Span, Stage, Stages};
use crate::tournament::bracket::tests::{Game, games, key, play_in, ranking};
use crate::{BestOf, Count, Keyed, Name, RoundRobin, Weekdays};

fn places(stage: &str, from: i64, to: i64) -> Places {
    let (from, to) = (Count::new(from).unwrap(), Count::new(to).unwrap());
    Places {
        stage: key(stage),
        from,
        to,
    }
}

/// Seven match days, from 16 January to 6 February.
fn regular() -> Stage {
    Stage {
        name: Name::new("Regular season").unwrap(),
        entrants: Entrants::Everyone,
        play: Play::RoundRobin(RoundRobin {
            starts: date(2027, 1, 16),
            days: Weekdays::new(vec![Weekday::Saturday, Weekday::Sunday]).unwrap(),
            matches_a_day: Count::new(4).unwrap(),
            times: Count::new(1).unwrap(),
            best_of: BestOf::new(1).unwrap(),
        }),
    }
}

fn bracket(from: Vec<Places>, games: Vec<Game>) -> Stage {
    Stage {
        name: Name::new("Play-in").unwrap(),
        entrants: Entrants::From(from),
        play: Play::Bracket(play_in(games, ranking())),
    }
}

fn with_play_in(play_in: Stage) -> Result<Stages, BadStage> {
    let stages = vec![(key("regular"), regular()), (key("play_in"), play_in)];
    let result = Stages::new(8, Keyed::new(stages).unwrap());
    result.map_err(|(stage, reason)| {
        assert_eq!(stage, key("play_in"));
        reason
    })
}

fn with_sources(from: Vec<Places>) -> BadStage {
    with_play_in(bracket(from, games())).unwrap_err()
}

#[test]
fn a_bracket_can_follow_a_round_robin() {
    let play_in = bracket(vec![places("regular", 5, 8)], games());
    let stages = with_play_in(play_in).unwrap();
    let order: Vec<String> = stages
        .all()
        .iter()
        .map(|(key, _)| key.to_string())
        .collect();
    assert_eq!(order, ["regular", "play_in"]);
    let span = |stage| {
        let Span {
            teams,
            starts,
            ends,
        } = stages.span(&key(stage)).unwrap();
        (teams, starts.to_string(), ends.to_string())
    };
    let expected = |teams, starts: &str, ends: &str| (teams, starts.into(), ends.into());
    assert_eq!(span("regular"), expected(8, "2027-01-16", "2027-02-06"));
    assert_eq!(span("play_in"), expected(4, "2027-02-07", "2027-02-10"));
    assert_eq!(stages.span(&key("playoffs")), None);
}

// spec: COMP-010
#[test]
fn a_stage_takes_teams_only_from_earlier_ones() {
    let missing = |stage: &str| BadStage::NoSuchStage(key(stage));
    assert_eq!(
        with_sources(vec![places("playoffs", 1, 4)]),
        missing("playoffs")
    );
    assert_eq!(
        with_sources(vec![places("play_in", 1, 4)]),
        missing("play_in")
    );
}

#[test]
fn places_exist_and_are_used_once() {
    let none = BadStage::NoSuchPlaces {
        stage: key("regular"),
        most: 8,
    };
    assert_eq!(with_sources(vec![places("regular", 6, 9)]), none);
    assert_eq!(with_sources(vec![places("regular", 8, 5)]), none);
    let twice = BadStage::PlaceTwice {
        stage: key("regular"),
        place: 6,
    };
    let sources = vec![places("regular", 5, 6), places("regular", 6, 7)];
    assert_eq!(with_sources(sources), twice);
}

#[test]
fn a_stage_has_two_to_sixty_four_teams() {
    let alone = with_sources(vec![places("regular", 5, 5)]);
    let count = |found| BadStage::TeamCount { found, most: 64 };
    assert_eq!(alone, count(1));
    let big = |teams| Stages::new(teams, Keyed::new(vec![(key("a"), regular())]).unwrap());
    for teams in [2, 64] {
        assert!(big(teams).is_ok());
    }
    for teams in [0, 1, 65] {
        assert_eq!(big(teams), Err((key("a"), count(teams))));
    }
}

#[test]
fn a_stage_starts_after_the_one_before() {
    let early = |day| {
        let mut games = games();
        games[1].1 = day;
        with_play_in(bracket(vec![places("regular", 5, 8)], games))
    };
    let reason = BadStage::TooEarly {
        stage: key("regular"),
        ends: date(2027, 2, 6),
    };
    assert_eq!(early(5), Err(reason.clone()));
    assert_eq!(early(6), Err(reason));
    assert!(early(7).is_ok());
}

#[test]
fn a_round_robin_starts_on_one_of_its_days() {
    let mut stage = regular();
    if let Play::RoundRobin(round_robin) = &mut stage.play {
        round_robin.starts = date(2027, 1, 15);
    }
    let stages = Keyed::new(vec![(key("regular"), stage)]).unwrap();
    let wrong = Stages::new(8, stages);
    assert_eq!(wrong, Err((key("regular"), BadStage::StartsOnFreeDay)));
}

#[test]
fn a_stage_waits_for_the_places_of_others() {
    let from = vec![places("regular", 5, 6), places("regular", 1, 2)];
    let stages = with_play_in(bracket(from, games())).unwrap();
    let team = |id: &str| crate::TeamId::new(id).unwrap();
    let everyone = ["a", "b", "c", "d", "e", "f", "g", "h"].map(team);
    let entrants = |stage, known: &[crate::TeamId]| {
        let known = [(key("regular"), known.to_vec())];
        stages.entrants(&key(stage), &everyone, &known.into())
    };
    let none = BTreeMap::new();
    assert_eq!(stages.entrants(&key("play_in"), &everyone, &none), None);
    assert_eq!(entrants("regular", &[]).as_deref(), Some(&everyone[..]));
    let expected = ["e", "f", "a", "b"].map(team);
    assert_eq!(
        entrants("play_in", &everyone).as_deref(),
        Some(&expected[..])
    );
    assert_eq!(entrants("play_in", &everyone[..5]), None);
    assert_eq!(entrants("none", &everyone), None);
}
