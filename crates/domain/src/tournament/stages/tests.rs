// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use jiff::civil::{Weekday, date};

use super::{Entrants, Play, Span, Stage, Stages};
use crate::tournament::bad_stage::BadStage;
use crate::tournament::bracket::tests::{Game, games, key, play_in, ranking};
use crate::tournament::source::{Elsewhere, Origin, Places, Pool, SplitPart};
use crate::{BestOf, Count, Keyed, Name, RoundRobin, Weekdays};

fn places(stage: &str, from: i64, to: i64) -> Places {
    let (from, to) = (Count::new(from).unwrap(), Count::new(to).unwrap());
    Places {
        of: Origin::Stage(key(stage)),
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
        of: Origin::Stage(key("regular")),
        most: 8,
    };
    assert_eq!(with_sources(vec![places("regular", 6, 9)]), none);
    assert_eq!(with_sources(vec![places("regular", 8, 5)]), none);
    let twice = BadStage::PlaceTwice {
        of: Origin::Stage(key("regular")),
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
        of: Origin::Stage(key("regular")),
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
    let pool = Pool {
        everyone: &everyone,
        elsewhere: &Elsewhere::new(),
    };
    let entrants = |stage, known: &[crate::TeamId]| {
        let known = [(key("regular"), known.to_vec())];
        stages.entrants(&key(stage), pool, &known.into())
    };
    let none = BTreeMap::new();
    assert_eq!(stages.entrants(&key("play_in"), pool, &none), None);
    assert_eq!(entrants("regular", &[]).as_deref(), Some(&everyone[..]));
    let expected = ["e", "f", "a", "b"].map(team);
    assert_eq!(
        entrants("play_in", &everyone).as_deref(),
        Some(&expected[..])
    );
    assert_eq!(entrants("play_in", &everyone[..5]), None);
    assert_eq!(entrants("none", &everyone), None);
}

fn elsewhere(from: i64, to: i64) -> Places {
    let league = SplitPart {
        tournament: "tournament:league".parse().unwrap(),
        split: key("spring"),
        stage: None,
    };
    Places {
        of: league.into(),
        ..places("regular", from, to)
    }
}

#[test]
fn teams_can_come_from_another_split() {
    let from = vec![places("regular", 1, 2), elsewhere(3, 4)];
    let stages = with_play_in(bracket(from, games())).unwrap();
    assert_eq!(stages.team_count(), 10);
    let team = |id: &str| crate::TeamId::new(id).unwrap();
    let everyone = ["a", "b", "c", "d", "e", "f", "g", "h"].map(team);
    let places = [(key("regular"), everyone.to_vec())].into();
    let entrants = |known: &Elsewhere| {
        let pool = Pool {
            everyone: &everyone,
            elsewhere: known,
        };
        stages.entrants(&key("play_in"), pool, &places)
    };
    assert_eq!(entrants(&Elsewhere::new()), None);
    let Origin::Split(league) = elsewhere(1, 1).of else {
        panic!("it is a stage");
    };
    let mut known = Elsewhere::from([(league, ["w", "x", "y"].map(team).to_vec())]);
    // It has only three places.
    assert_eq!(entrants(&known), None);
    for teams in known.values_mut() {
        teams.push(team("z"));
    }
    let expected = ["a", "b", "y", "z"].map(team);
    assert_eq!(entrants(&known).as_deref(), Some(&expected[..]));
    // A seed that the split didn't decide has no source in it.
    assert_eq!(stages.source(&key("play_in"), 3), None);
    let source = stages.source(&key("play_in"), 2);
    assert_eq!(source, Some((&key("regular"), 2)));

    let twice = with_sources(vec![elsewhere(1, 2), elsewhere(2, 3)]);
    let of = elsewhere(1, 1).of;
    assert_eq!(twice, BadStage::PlaceTwice { of, place: 2 });
    let Origin::Split(league) = elsewhere(1, 1).of else {
        panic!("it is a stage");
    };
    let backwards = with_sources(vec![elsewhere(4, 1)]);
    assert_eq!(backwards, BadStage::Backwards(league));
}

#[test]
fn a_split_ranks_those_who_fell_later_higher() {
    let stages = with_play_in(bracket(vec![places("regular", 5, 8)], games())).unwrap();
    assert_eq!(stages.team_count(), 8);
    let teams = |ids: &str| -> Vec<crate::TeamId> {
        let ids = ids.chars();
        ids.map(|id| crate::TeamId::new(&id.to_string()).unwrap())
            .collect()
    };
    let mut places = BTreeMap::from([(key("regular"), teams("abcdefgh"))]);
    assert_eq!(stages.ranking(&places), None);
    places.insert(key("play_in"), teams("hgfe"));
    assert_eq!(stages.ranking(&places), Some(teams("hgfeabcd")));
}

#[test]
fn a_later_season_has_the_same_stages() {
    let from = || vec![places("regular", 5, 8)];
    let stages = with_play_in(bracket(from(), games())).unwrap();
    let days = (date(2027, 1, 16), date(2027, 2, 10));
    assert_eq!(stages.days(), Some(days));
    let moved = stages.moved(52);
    assert_eq!(moved.days(), Some((date(2028, 1, 15), date(2028, 2, 9))));
    let (regular, play_in) = (moved.all().get(&key("regular")), key("play_in"));
    let Some(Play::RoundRobin(regular)) = regular.map(|stage| &stage.play) else {
        panic!("{regular:?}");
    };
    assert_eq!(regular.starts, date(2028, 1, 15));
    let Play::Bracket(last) = &moved.all().get(&play_in).unwrap().play else {
        panic!("{moved:?}");
    };
    let days = last.matches.iter().map(|(_, one)| one.date);
    let expected = [(2, 6), (2, 6), (2, 9)].map(|(month, day)| date(2028, month, day));
    assert_eq!(days.collect::<Vec<_>>(), expected);
    // The rules are the same as if someone had written the later days.
    let again = Stages::new(8, moved.all().clone()).unwrap();
    assert_eq!(again, moved);
}
