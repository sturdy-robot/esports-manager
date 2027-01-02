// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Small tournaments of three teams.

use domain::{
    BestOf, Bracket, BracketMatch, Count, Entrants, Key, Keyed, Name, Places, Play, RoundRobin,
    Side, Split, Stage, Stages, TeamList, Tournament, Weekday, Weekdays,
};

pub(crate) fn key(text: &str) -> Key {
    Key::new(text).unwrap()
}

fn name(text: &str) -> Name {
    Name::new(text).unwrap()
}

fn seed(number: i64) -> Side {
    Side::Seed(Count::new(number).unwrap())
}

fn round_robin(starts: &str) -> Play {
    meetings(starts, 1, 3)
}

fn meetings(starts: &str, times: i64, best_of: i64) -> Play {
    Play::RoundRobin(RoundRobin {
        starts: starts.parse().unwrap(),
        days: Weekdays::new(vec![Weekday::Saturday]).unwrap(),
        matches_a_day: Count::new(1).unwrap(),
        times: Count::new(times).unwrap(),
        best_of: BestOf::new(best_of).unwrap(),
    })
}

pub(crate) fn bracket(matches: Vec<(&str, &str, Side, Side)>, ranking: Vec<Side>) -> Play {
    let matches = matches.into_iter().map(|(name, date, first, second)| {
        let one = BracketMatch {
            date: date.parse().unwrap(),
            best_of: BestOf::new(5).unwrap(),
            sides: (first, second),
        };
        (key(name), one)
    });
    Play::Bracket(Bracket {
        matches: Keyed::new(matches.collect()).unwrap(),
        ranking,
    })
}

fn best(stage: &str, last: i64) -> Entrants {
    Entrants::From(vec![Places {
        stage: key(stage),
        from: Count::new(1).unwrap(),
        to: Count::new(last).unwrap(),
    }])
}

pub(crate) fn stage(text: &str, entrants: Entrants, play: Play) -> (Key, Stage) {
    let stage = Stage {
        name: name(text),
        entrants,
        play,
    };
    (key(&text.to_lowercase()), stage)
}

fn split(text: &str, stages: Vec<(Key, Stage)>) -> (Key, Split) {
    let split = Split {
        name: name(text),
        stages: Stages::new(3, Keyed::new(stages).unwrap()).unwrap(),
    };
    (key(&text.to_lowercase()), split)
}

fn tournament(teams: [&str; 3], splits: Vec<(Key, Split)>) -> Tournament {
    let teams = teams.map(|id| id.parse().unwrap());
    Tournament {
        name: name("Cup"),
        full_name: None,
        genders: domain::WordGenders::default(),
        region: None,
        teams: TeamList::new(teams.into()).unwrap(),
        splits: Keyed::new(splits).unwrap(),
    }
}

/// Two splits, each with a stage for everyone, one for the best and a final.
pub(crate) fn cup(teams: [&str; 3]) -> Tournament {
    let half = |text, [all, best_of_all, last]: [&str; 3]| {
        let winner = vec![Side::Winner(key("last")), Side::Loser(key("last"))];
        let last = bracket(vec![("last", last, seed(1), seed(2))], winner);
        let stages = vec![
            stage("All", Entrants::Everyone, round_robin(all)),
            stage("Best", best("all", 2), round_robin(best_of_all)),
            stage("Final", best("best", 2), last),
        ];
        split(text, stages)
    };
    let splits = vec![
        half("One", ["2027-01-16", "2027-03-06", "2027-03-20"]),
        half("Two", ["2027-07-17", "2027-09-04", "2027-09-18"]),
    ];
    tournament(teams, splits)
}

/// A single table, in which everyone meets this many times.
pub(crate) fn league(teams: [&str; 3], times: i64, best_of: i64) -> Tournament {
    let play = meetings("2027-01-16", times, best_of);
    let stages = vec![stage("All", Entrants::Everyone, play)];
    tournament(teams, vec![split("One", stages)])
}

/// The best team of the first stage waits in the final.
pub(crate) fn knockout(teams: [&str; 3]) -> Tournament {
    tournament(teams, vec![split("One", knockout_stages())])
}

/// A knockout whose two best teams meet again in a last stage.
pub(crate) fn play_in(teams: [&str; 3]) -> Tournament {
    let winner = vec![Side::Winner(key("only")), Side::Loser(key("only"))];
    let only = bracket(vec![("only", "2027-04-03", seed(1), seed(2))], winner);
    let mut stages = knockout_stages();
    stages.push(stage("Title", best("final", 2), only));
    tournament(teams, vec![split("One", stages)])
}

/// The one that loses the first match can still win the title.
pub(crate) fn second_chance(teams: [&str; 3]) -> Tournament {
    chances(
        teams,
        Side::Winner(key("second")),
        Side::Loser(key("second")),
    )
}

/// The one that loses the first match can even lose the second one.
pub(crate) fn third_chance(teams: [&str; 3]) -> Tournament {
    chances(
        teams,
        Side::Loser(key("second")),
        Side::Winner(key("second")),
    )
}

/// Who comes from the second match to the third, and who doesn't.
fn chances(teams: [&str; 3], goes_on: Side, is_out: Side) -> Tournament {
    let (won, lost) = (
        |text| Side::Winner(key(text)),
        |text| Side::Loser(key(text)),
    );
    let matches = vec![
        ("first", "2027-03-13", seed(1), seed(2)),
        ("second", "2027-03-20", lost("first"), seed(3)),
        ("third", "2027-03-27", won("first"), goes_on),
    ];
    let ranking = vec![won("third"), lost("third"), is_out];
    let stages = vec![stage(
        "Final",
        Entrants::Everyone,
        bracket(matches, ranking),
    )];
    tournament(teams, vec![split("One", stages)])
}

fn knockout_stages() -> Vec<(Key, Stage)> {
    let (won, lost) = (
        |text| Side::Winner(key(text)),
        |text| Side::Loser(key(text)),
    );
    let matches = vec![
        ("first", "2027-03-13", seed(2), seed(3)),
        ("last", "2027-03-20", seed(1), won("first")),
    ];
    let ranking = vec![won("last"), lost("last"), lost("first")];
    vec![
        stage("All", Entrants::Everyone, round_robin("2027-01-16")),
        stage("Final", best("all", 3), bracket(matches, ranking)),
    ]
}
