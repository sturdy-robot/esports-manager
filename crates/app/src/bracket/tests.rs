// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{
    BestOf, Count, Elsewhere, Entrants, Keyed, Match, Origin, Places, Play, Pool, RoundRobin,
    Score, Side, Stages, TeamId, Weekday, Weekdays,
};

use super::{
    BracketFact, BracketMatchView, BracketOutcome, BracketSource, BracketView, PartName, RoundName,
    Stage, decides_title,
};
use crate::KeptMatch;
use crate::draw::{final_places, of_stage};
use crate::test_world::{bracket, key, stage};

fn seed(place: i64) -> Side {
    Side::Seed(Count::new(place).unwrap())
}

fn won(game: &str) -> Side {
    Side::Winner(key(game))
}

fn lost(game: &str) -> Side {
    Side::Loser(key(game))
}

fn places(stage: &str, from: i64, to: i64) -> Places {
    Places {
        of: Origin::Stage(key(stage)),
        from: Count::new(from).unwrap(),
        to: Count::new(to).unwrap(),
    }
}

/// A league of eight. Places 5 to 8 play for two places among the best six.
fn league() -> Stages {
    let day = |number: i8| format!("2027-02-{number:02}");
    let days = [6, 7, 10, 13, 14, 20, 21].map(day);
    let [_, seventh, tenth, one, two, three, four] = &days;
    let regular = Play::RoundRobin(RoundRobin {
        starts: "2027-01-16".parse().unwrap(),
        days: Weekdays::new(vec![Weekday::Saturday, Weekday::Sunday]).unwrap(),
        matches_a_day: Count::new(4).unwrap(),
        times: Count::new(1).unwrap(),
        best_of: BestOf::ONE,
    });
    let play_in = bracket(
        vec![
            ("first", seventh, seed(1), seed(2)),
            ("second", seventh, seed(3), seed(4)),
            ("last", tenth, lost("first"), won("second")),
        ],
        vec![won("first"), won("last"), lost("last"), lost("second")],
    );
    let playoffs = bracket(
        vec![
            ("u1", one, seed(4), seed(5)),
            ("u2", one, seed(3), seed(6)),
            ("u3", two, seed(1), won("u1")),
            ("u4", two, seed(2), won("u2")),
            ("l1", two, lost("u1"), lost("u2")),
            ("uf", three, won("u3"), won("u4")),
            ("l2", three, lost("u3"), won("l1")),
            ("l3", four, lost("u4"), won("l2")),
            ("lf", "2027-02-27", lost("uf"), won("l3")),
            ("final", "2027-02-28", won("uf"), won("lf")),
        ],
        vec![
            won("final"),
            lost("final"),
            lost("lf"),
            lost("l3"),
            lost("l2"),
            lost("l1"),
        ],
    );
    let best = vec![places("regular", 1, 4), places("qualifier", 1, 2)];
    let stages = vec![
        stage("Regular", Entrants::Everyone, regular),
        stage(
            "Qualifier",
            Entrants::From(vec![places("regular", 5, 8)]),
            play_in,
        ),
        stage("Playoffs", Entrants::From(best), playoffs),
    ];
    Stages::new(8, Keyed::new(stages).unwrap()).unwrap()
}

const NAMES: [&str; 8] = ["a", "b", "c", "d", "e", "f", "g", "h"];

fn team(name: &str) -> TeamId {
    TeamId::new(name).unwrap()
}

fn kept(stage: &str, number: u16, teams: (&str, &str), score: Option<(u8, u8)>) -> KeptMatch {
    let best_of =
        BestOf::new(score.map_or(1, |(one, other)| i64::from(one.max(other)) * 2 - 1)).unwrap();
    KeptMatch {
        stage: key(stage),
        number,
        game: Match {
            date: "2027-02-07".parse().unwrap(),
            best_of,
            teams: (team(teams.0), team(teams.1)),
        },
        score: score.and_then(|(first, second)| Score::new(best_of, first, second)),
    }
}

/// Every match of the regular season, in which `a` is first and `h` is last.
fn regular() -> Vec<KeptMatch> {
    let pairs = (0..8).flat_map(|first| (first + 1..8).map(move |second| (first, second)));
    let game = |(number, (first, second)): (u16, (usize, usize))| {
        kept(
            "regular",
            number,
            (NAMES[first], NAMES[second]),
            Some((1, 0)),
        )
    };
    (1..).zip(pairs).map(game).collect()
}

fn view(name: &str, matches: &[KeptMatch]) -> BracketView {
    let (stages, everyone) = (league(), NAMES.map(team));
    let key = key(name);
    let Play::Bracket(bracket) = &stages.all().get(&key).unwrap().play else {
        panic!("{name} is a table");
    };
    let pool = Pool {
        everyone: &everyone,
        elsewhere: &Elsewhere::new(),
    };
    let places = final_places(&stages, pool, matches);
    let stage = Stage {
        bracket,
        stages: &stages,
        key: &key,
        teams: stages.entrants(&key, pool, &places),
        matches: &of_stage(matches, &key),
    };
    stage.view()
}

fn teams(one: &BracketMatchView) -> [Option<&str>; 2] {
    [&one.first, &one.second].map(|side| side.team.as_deref())
}

// spec: COMP-017
#[test]
fn a_bracket_without_teams_says_where_they_come_from() {
    let view = view("qualifier", &regular()[1..]);
    let [first, _, last] = &view.matches[..] else {
        panic!("{view:?}");
    };
    assert_eq!(teams(first), [None, None]);
    let place = |place| BracketSource::Place {
        stage: "Regular".to_owned(),
        place,
    };
    assert_eq!(
        (&first.first.from, &first.second.from),
        (&place(5), &place(6))
    );
    assert_eq!(last.first.from, BracketSource::Loser { of: 0 });
    assert_eq!(last.second.from, BracketSource::Winner { of: 1 });
    assert_eq!(first.score, None);
}

// spec: COMP-017
#[test]
fn a_play_in_says_what_each_match_is_for() {
    let view = view("qualifier", &[]);
    let rounds: Vec<RoundName> = view.matches.iter().map(|one| one.round).collect();
    let between = |first, second| RoundName::Places { first, second };
    assert_eq!(rounds, [between(5, 6), between(7, 8), RoundName::LastPlace]);
    assert!(view.matches.iter().all(|one| one.part == PartName::Single));
    let goes_on = || BracketOutcome::GoesOn {
        stage: "Playoffs".to_owned(),
    };
    let plays = |of| BracketOutcome::PlaysOn { of };
    let outcomes: Vec<_> = view
        .matches
        .iter()
        .map(|one| (one.winner.clone(), one.loser.clone()))
        .collect();
    let expected = [
        (goes_on(), plays(2)),
        (plays(2), BracketOutcome::Out),
        (goes_on(), BracketOutcome::Out),
    ];
    assert_eq!(outcomes, expected);
    let facts = [
        BracketFact::GivesPlaces {
            count: 2,
            stage: "Playoffs".to_owned(),
        },
        BracketFact::SecondChance { first: 5, last: 6 },
        BracketFact::MustWin {
            first: 7,
            last: 8,
            times: 2,
        },
    ];
    assert_eq!(view.facts, facts);
}

#[test]
fn one_win_is_nothing_special() {
    let day = "2027-02-07";
    let play = bracket(
        vec![
            ("one", day, seed(1), seed(4)),
            ("other", day, seed(2), seed(3)),
        ],
        vec![won("one"), won("other"), lost("one"), lost("other")],
    );
    let stages = vec![
        stage("Qualifier", Entrants::Everyone, play),
        stage(
            "Playoffs",
            Entrants::From(vec![places("qualifier", 1, 2)]),
            bracket(
                vec![("final", "2027-02-20", seed(1), seed(2))],
                vec![won("final"), lost("final")],
            ),
        ),
    ];
    let stages = Stages::new(4, Keyed::new(stages).unwrap()).unwrap();
    let key = key("qualifier");
    let Play::Bracket(bracket) = &stages.all().get(&key).unwrap().play else {
        panic!("it is a table");
    };
    let stage = Stage {
        bracket,
        stages: &stages,
        key: &key,
        teams: None,
        matches: &[],
    };
    let gives = BracketFact::GivesPlaces {
        count: 2,
        stage: "Playoffs".to_owned(),
    };
    assert_eq!(stage.view().facts, [gives]);
}

// spec: COMP-016
#[test]
fn results_bring_teams_into_a_bracket() {
    let mut matches = regular();
    matches.push(kept("qualifier", 1, ("e", "f"), Some((0, 2))));
    matches.push(kept("qualifier", 2, ("g", "h"), Some((2, 1))));
    let [e, f, g] = ["team:e", "team:f", "team:g"];
    let play_in = view("qualifier", &matches);
    assert_eq!(play_in.matches[0].score, Some((0, 2)));
    assert_eq!(teams(&play_in.matches[2]), [Some(e), Some(g)]);
    assert!(play_in.is_waiting_for(e) && !play_in.is_waiting_for(f));
    // The best four know their places, and the others don't yet.
    assert_eq!(teams(&view("playoffs", &matches).matches[0]), [None, None]);
    matches.push(kept("qualifier", 3, ("e", "g"), Some((3, 2))));
    let playoffs = view("playoffs", &matches);
    assert_eq!(teams(&playoffs.matches[0]), [Some("team:d"), Some(f)]);
    assert_eq!(teams(&playoffs.matches[1]), [Some("team:c"), Some(e)]);
    assert_eq!(teams(&playoffs.matches[2]), [Some("team:a"), None]);
}

// spec: COMP-017
#[test]
fn playoffs_have_an_upper_and_a_lower_part() {
    let view = view("playoffs", &[]);
    let places: Vec<(RoundName, PartName, u32)> = view
        .matches
        .iter()
        .map(|one| (one.round, one.part, one.column))
        .collect();
    let (upper, lower) = (PartName::Upper, PartName::Lower);
    let number = |number| RoundName::Number { number };
    let below = |number| RoundName::Lower { number };
    let expected = [
        (number(1), upper, 1),
        (number(1), upper, 1),
        (RoundName::Semifinal, upper, 2),
        (RoundName::Semifinal, upper, 2),
        (below(1), lower, 2),
        (RoundName::UpperFinal, upper, 3),
        (below(2), lower, 3),
        (below(3), lower, 4),
        (RoundName::LowerFinal, lower, 5),
        (RoundName::GrandFinal, PartName::Final, 6),
    ];
    assert_eq!(places, expected);
    let hours: Vec<u8> = view.matches.iter().map(|one| one.hour).collect();
    assert_eq!(hours, [13, 16, 13, 16, 19, 13, 16, 13, 13, 13]);
    let last = &view.matches[9];
    assert_eq!(
        (&last.winner, &last.loser),
        (&BracketOutcome::Champion, &BracketOutcome::Out)
    );
    let skips = BracketFact::Skips {
        count: 2,
        stage: "Regular".to_owned(),
    };
    assert_eq!(view.facts, [BracketFact::TwoLosses, skips]);
}

#[test]
fn only_the_last_match_of_the_playoffs_decides_the_title() {
    let stages = league();
    let keys = stages.all().iter().map(|(key, _)| key.clone());
    let all = keys.flat_map(|key| (0..40).map(move |number| (key.clone(), number)));
    let titles: Vec<_> = all
        .filter(|(key, number)| decides_title(&stages, key, *number))
        .collect();
    assert_eq!(titles, [(key("playoffs"), 10)]);
}
