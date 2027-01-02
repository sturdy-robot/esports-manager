// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use jiff::civil::{Date, Weekday};

use super::{BadLink, Links};
use crate::tournament::bracket::tests::{key, loser, seed, winner};
use crate::{
    BadStage, BestOf, Bracket, BracketMatch, Count, Entrants, Keyed, Name, Origin, Places, Play,
    RoundRobin, Split, SplitPart, Stage, Stages, TeamId, TeamList, Tournament, TournamentId,
    Weekdays,
};

type All = BTreeMap<TournamentId, Tournament>;

/// A text such as `a/one` or `a/one/all`.
fn part(text: &str) -> SplitPart {
    let parts: Vec<&str> = text.split('/').collect();
    SplitPart {
        tournament: TournamentId::new(parts[0]).unwrap(),
        split: key(parts[1]),
        stage: parts.get(2).map(|stage| key(stage)),
    }
}

/// A text without a `/` is a stage.
fn origin(text: &str) -> Origin {
    if text.contains('/') {
        Origin::Split(part(text))
    } else {
        Origin::Stage(key(text))
    }
}

fn places<Of>(of: Of, from: i64, to: i64) -> Places<Of> {
    let (from, to) = (Count::new(from).unwrap(), Count::new(to).unwrap());
    Places { of, from, to }
}

type Source<'a> = (&'a str, i64, i64);

/// A single match between two teams, or one match day for more of them.
fn stage(text: &str, day: &str, sources: &[Source<'_>]) -> (crate::Key, Stage) {
    let date: Date = day.parse().unwrap();
    let teams: i64 = sources.iter().map(|(_, from, to)| to + 1 - from).sum();
    let best_of = BestOf::new(1).unwrap();
    let play = if teams == 2 {
        let sides = (seed(1), seed(2));
        let only = BracketMatch {
            date,
            best_of,
            sides,
        };
        Play::Bracket(Bracket {
            matches: Keyed::new(vec![(key("only"), only)]).unwrap(),
            ranking: vec![winner("only"), loser("only")],
        })
    } else {
        Play::RoundRobin(RoundRobin {
            starts: date,
            days: Weekdays::new(Weekday::Monday.cycle_forward().take(7).collect()).unwrap(),
            matches_a_day: Count::new(64).unwrap(),
            times: Count::new(1).unwrap(),
            best_of,
        })
    };
    let from = sources.iter();
    let from = from.map(|(of, from, to)| places(origin(of), *from, *to));
    let stage = Stage {
        name: Name::new("Stage").unwrap(),
        entrants: if sources.is_empty() {
            Entrants::Everyone
        } else {
            Entrants::From(from.collect())
        },
        play,
    };
    (key(text), stage)
}

fn tournament(teams: &[&str], splits: Vec<(&str, Vec<(crate::Key, Stage)>)>) -> Tournament {
    let splits = splits.into_iter().map(|(name, stages)| {
        let split = Split {
            name: Name::new("Split").unwrap(),
            stages: Stages::new(teams.len(), Keyed::new(stages).unwrap()).unwrap(),
        };
        (key(name), split)
    });
    let team = |name: &&str| TeamId::new(name).unwrap();
    Tournament {
        name: Name::new("Tournament").unwrap(),
        full_name: None,
        genders: crate::WordGenders::default(),
        region: None,
        teams: TeamList::new(teams.iter().map(team).collect()).unwrap(),
        splits: Keyed::new(splits.collect()).unwrap(),
        next_season: None,
    }
}

/// Four teams play from 1 to 3 March, and the best two on 5 March. The same again
/// in June.
fn league(teams: [&str; 4]) -> Tournament {
    let split = |month: u8| {
        vec![
            stage("all", &format!("2027-0{month}-01"), &[]),
            stage("top", &format!("2027-0{month}-05"), &[("all", 1, 2)]),
        ]
    };
    tournament(&teams, vec![("one", split(3)), ("two", split(6))])
}

/// Two leagues, and an event with these stages.
fn world(event: Vec<(crate::Key, Stage)>) -> All {
    let leagues = [
        ("a", league(["a1", "a2", "a3", "a4"])),
        ("b", league(["b1", "b2", "b3", "b4"])),
        ("event", tournament(&[], vec![("only", event)])),
    ];
    leagues
        .map(|(id, one)| (TournamentId::new(id).unwrap(), one))
        .into()
}

fn check(all: &All, id: &str) -> Vec<(String, BadStage)> {
    let bad = Links::new(all).check(&TournamentId::new(id).unwrap());
    bad.into_iter()
        .map(|BadLink { stage, reason }| {
            let stage = stage.map_or("next".to_owned(), |(split, stage)| {
                format!("{split}/{stage}")
            });
            (stage, reason)
        })
        .collect()
}

/// What is wrong with an event on this day that has these sources.
fn event(day: &str, sources: &[Source<'_>]) -> Option<BadStage> {
    let all = world(vec![stage("first", day, sources)]);
    assert_eq!(check(&all, "a"), []);
    let mut bad = check(&all, "event").into_iter();
    let (stage, reason) = bad.next()?;
    assert_eq!((stage.as_str(), bad.next()), ("only/first", None));
    Some(reason)
}

// spec: COMP-001
#[test]
fn an_event_takes_places_of_leagues() {
    for sources in [
        &[("a/one", 1, 2), ("b/one", 1, 2)][..],
        &[("a/one", 1, 1), ("b/one", 4, 4)],
        &[("a/one", 3, 4)],
        &[("a/one/all", 1, 4), ("b/one/top", 1, 2)],
        // Different places of the same split are different teams.
        &[("a/one", 1, 1), ("a/one", 3, 3)],
    ] {
        assert_eq!(event("2027-03-06", sources), None, "{sources:?}");
    }
}

// spec: COMP-002
#[test]
fn an_event_takes_only_places_that_are_there() {
    let sources = |of| [("b/one", 1, 1), (of, 1, 1)];
    for missing in ["a/three", "a/one/last", "c/one"] {
        let expected = BadStage::NoSuchSplit(part(missing));
        assert_eq!(event("2027-03-06", &sources(missing)), Some(expected));
    }
    for (of, most) in [("a/one", 4), ("a/one/top", 2)] {
        let many = [("b/one", 1, 1), (of, 1, 5)];
        let of = origin(of);
        let expected = BadStage::NoSuchPlaces { of, most };
        assert_eq!(event("2027-03-06", &many), Some(expected));
    }
}

#[test]
fn an_event_starts_after_the_leagues_that_fill_it() {
    let early = |of: &str, day: &str| BadStage::TooEarly {
        of: origin(of),
        ends: day.parse().unwrap(),
    };
    let whole = [("a/one", 1, 1), ("b/one", 1, 1)];
    let expected = early("a/one", "2027-03-05");
    assert_eq!(event("2027-03-05", &whole), Some(expected));
    assert_eq!(event("2027-03-06", &whole), None);
    // One stage of a split can be over before the rest.
    let table = [("a/one/all", 1, 1), ("b/one/all", 1, 1)];
    let expected = early("a/one/all", "2027-03-03");
    assert_eq!(event("2027-03-03", &table), Some(expected));
    assert_eq!(event("2027-03-04", &table), None);
}

#[test]
fn nobody_waits_for_a_split_that_waits_for_them() {
    let circle = |of| BadStage::Circle(part(of));
    let itself = [("event/only", 1, 1), ("a/one", 1, 1)];
    assert_eq!(event("2027-03-06", &itself), Some(circle("event/only")));

    let first = stage(
        "first",
        "2027-04-01",
        &[("other/only", 1, 1), ("a/one", 1, 1)],
    );
    let last = stage("last", "2027-04-02", &[("first", 1, 2)]);
    let mut all = world(vec![first, last]);
    let other = stage(
        "first",
        "2027-04-10",
        &[("event/only/last", 1, 1), ("b/one", 1, 1)],
    );
    let other = tournament(&[], vec![("only", vec![other])]);
    all.insert(TournamentId::new("other").unwrap(), other);
    let found = |reason| vec![("only/first".to_owned(), reason)];
    assert_eq!(check(&all, "event"), found(circle("other/only")));
    assert_eq!(check(&all, "other"), found(circle("event/only/last")));
}

#[test]
fn a_team_never_comes_from_two_sources() {
    let twice = |first: &str, second: &str| {
        let both = [origin(first), origin(second)];
        Some(BadStage::SameTeam(Box::new(both)))
    };
    let both = |first, second| event("2027-07-01", &[(first, 1, 1), (second, 1, 1)]);
    // The same team can win both splits, and both the table and the split.
    assert_eq!(both("a/one", "a/two"), twice("a/one", "a/two"));
    assert_eq!(both("a/one/all", "a/one"), twice("a/one/all", "a/one"));
    assert_eq!(both("a/one", "b/two"), None);

    let all = |second: &[Source<'_>]| {
        let first = [("a/one", 1, 2), ("b/one", 3, 3)];
        world(vec![
            stage("first", "2027-04-01", &first),
            stage("last", "2027-06-10", second),
        ])
    };
    let last = |second: &[Source<'_>]| {
        let mut bad = check(&all(second), "event").into_iter();
        bad.next().map(|(stage, reason)| {
            assert_eq!(stage, "only/last");
            reason
        })
    };
    // A play-in for the third place of b, whose best two don't need it.
    assert_eq!(last(&[("first", 1, 1), ("b/one", 1, 2)]), None);
    assert_eq!(
        last(&[("b/one", 1, 3), ("first", 1, 1)]),
        twice("b/one", "first")
    );
    assert_eq!(
        last(&[("first", 1, 1), ("b/two", 1, 1)]),
        twice("first", "b/two")
    );
    // The winner of the event also comes from a league.
    let mut all = all(&[("first", 1, 2)]);
    let next = [("event/only", 1, 1), ("b/two", 1, 1)];
    let next = tournament(
        &[],
        vec![("only", vec![stage("first", "2027-07-01", &next)])],
    );
    all.insert(TournamentId::new("next").unwrap(), next);
    let (_, reason) = check(&all, "next").pop().unwrap();
    assert_eq!(Some(reason), twice("event/only", "b/two"));
}

#[test]
fn a_league_can_take_the_winner_of_its_own_earlier_split_only_once() {
    let mut league = league(["a1", "a2", "a3", "a4"]);
    let second = |sources: &[Source<'_>]| {
        vec![
            stage("all", "2027-06-01", &[]),
            stage("top", "2027-06-05", sources),
        ]
    };
    let mut reason = |sources: &[Source<'_>]| {
        let first = vec![stage("all", "2027-03-01", &[])];
        let splits = vec![("one", first), ("two", second(sources))];
        league = tournament(&["a1", "a2", "a3", "a4"], splits);
        let all = [(TournamentId::new("a").unwrap(), league.clone())].into();
        check(&all, "a").pop().map(|(_, reason)| reason)
    };
    assert_eq!(reason(&[("a/one", 1, 2)]), None);
    let twice = BadStage::SameTeam(Box::new([origin("all"), origin("a/one")]));
    assert_eq!(reason(&[("all", 1, 1), ("a/one", 1, 1)]), Some(twice));
}

#[test]
fn next_season_has_as_many_teams() {
    let next = |sources: &[Source<'_>]| {
        let mut all = world(vec![stage("first", "2027-07-01", &[("a/one", 1, 2)])]);
        let a = all.get_mut(&TournamentId::new("a").unwrap()).unwrap();
        let sources = sources.iter();
        let sources = sources.map(|(of, from, to)| places(part(of), *from, *to));
        a.next_season = Some(sources.collect());
        let mut bad = check(&all, "a").into_iter();
        bad.next().map(|(list, reason)| {
            assert_eq!(list, "next");
            reason
        })
    };
    assert_eq!(next(&[("a/two", 1, 3), ("b/two", 1, 1)]), None);
    let room = |found| Some(BadStage::Room { room: 4, found });
    assert_eq!(next(&[("a/two", 1, 3)]), room(3));
    assert_eq!(next(&[("a/two", 1, 4), ("b/two", 1, 1)]), room(5));
    assert_eq!(next(&[]), room(0));
    let twice = BadStage::PlaceTwice {
        of: origin("a/two"),
        place: 3,
    };
    let sources = [("a/two", 1, 3), ("a/two", 3, 3)];
    assert_eq!(next(&sources), Some(twice));
    let backwards = Some(BadStage::Backwards(part("a/two")));
    assert_eq!(next(&[("a/two", 3, 1), ("b/two", 1, 4)]), backwards);
    let missing = Some(BadStage::NoSuchSplit(part("c/two")));
    assert_eq!(next(&[("a/two", 1, 3), ("c/two", 1, 1)]), missing);
    let same = BadStage::SameTeam(Box::new([origin("a/two"), origin("a/one")]));
    assert_eq!(next(&[("a/two", 1, 3), ("a/one", 1, 1)]), Some(same));
}

#[test]
fn a_tournament_knows_every_split_it_needs() {
    let sources = [("a/one", 1, 1), ("b/one/all", 1, 1)];
    let all = world(vec![stage("first", "2027-07-01", &sources)]);
    let event = &all[&TournamentId::new("event").unwrap()];
    let needed: Vec<String> = event.outside().map(ToString::to_string).collect();
    let expected = ["a/one", "b/one/all"].map(|text| format!("tournament:{text}"));
    assert_eq!(needed, expected);
    assert_eq!(all[&TournamentId::new("a").unwrap()].outside().count(), 0);
    let none = TournamentId::new("none").unwrap();
    assert_eq!(Links::new(&all).check(&none), []);
}
