// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reads tournaments from real files, right and wrong ones.

#[cfg(test)]
#[expect(dead_code, reason = "each test file uses a part of it")]
mod disk;

use app::{BadPicture, BadStage, Key, Place, Problem, Reason, Rule, Side};
use domain::{Entrants, Play, TournamentId};

use disk::{Disk, TEAM, one};

const FILE: &str = "base/tournaments/cup.ron";

/// Its lines start at 1, so a test can count them.
const CUP: &str = r#"(tournaments: {"tournament:cup": (
  name: "Cup",
  full_name: "The Cup of Brazil",
  region: "region:brazil",
  teams: ["team:jacare", "team:chaleira"],
  splits: {
    "spring": (
      name: "Spring",
      stages: {
        "regular": RoundRobin(
          name: "Regular season",
          starts: "2027-01-16", days: [Saturday, Sunday],
          matches_a_day: 1, times: 2, best_of: 1,
        ),
        "final": Bracket(
          name: "Final",
          teams: [Places(stage: "regular", from: 1, to: 2)],
          matches: {
            "one": (date: "2027-01-23", best_of: 5, sides: (Seed(1), Seed(2))),
          },
          ranking: [Winner("one"), Loser("one")],
        ),
      },
    ),
  },
)})"#;

fn disk(cup: &str) -> Disk {
    Disk::with_base()
        .write("base/teams/chaleira.ron", one("team:chaleira", TEAM))
        .write(FILE, cup)
}

/// The only problem after changing some of the text.
#[cfg(test)]
fn problem(before: &str, after: &str) -> (Place, Option<String>, Reason) {
    assert_eq!(CUP.matches(before).count(), 1, "{before}");
    let problems = disk(&CUP.replace(before, after))
        .load(&["base"])
        .unwrap_err();
    let [
        Problem {
            file,
            place,
            field,
            reason,
        },
    ] = <[Problem; 1]>::try_from(problems).unwrap();
    assert_eq!(file, FILE);
    (place.unwrap(), field, reason)
}

const fn at(line: usize, column: usize) -> Place {
    Place { line, column }
}

#[cfg(test)]
fn key(text: &str) -> Key {
    Key::new(text).unwrap()
}

#[test]
fn a_tournament_keeps_the_order_of_its_file() {
    let world = disk(CUP).load(&["base"]).unwrap();
    let id: TournamentId = "tournament:cup".parse().unwrap();
    let cup = &world.tournaments[&id];
    assert_eq!(cup.name.to_string(), "Cup");
    let full_name = cup.full_name.as_ref().map(ToString::to_string);
    assert_eq!(full_name.as_deref(), Some("The Cup of Brazil"));
    assert_eq!(cup.region, Some("region:brazil".parse().unwrap()));
    let teams: Vec<String> = cup
        .teams
        .as_slice()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(teams, ["team:jacare", "team:chaleira"]);

    let spring = cup.splits.get(&key("spring")).unwrap();
    let stages: Vec<_> = spring.stages.all().iter().collect();
    let [(first, regular), (second, last)] = stages[..] else {
        panic!("{stages:?}");
    };
    // By name, the final would come first.
    assert_eq!((first, second), (&key("regular"), &key("final")));
    assert_eq!(regular.entrants, Entrants::Everyone);
    assert!(matches!(last.entrants, Entrants::From(_)));
    let (Play::RoundRobin(regular), Play::Bracket(last)) = (&regular.play, &last.play) else {
        panic!("{regular:?} {last:?}");
    };
    let days: Vec<String> = regular
        .match_days(2)
        .iter()
        .map(|day| day.date.to_string())
        .collect();
    assert_eq!(days, ["2027-01-16", "2027-01-17"]);
    assert_eq!(
        last.ranking,
        [Side::Winner(key("one")), Side::Loser(key("one"))]
    );
}

#[test]
fn every_weekday_can_have_matches() {
    let days = "[Monday, Tuesday, Wednesday, Thursday, Friday, Saturday, Sunday]";
    let cup = CUP
        .replace("[Saturday, Sunday]", days)
        .replace("times: 2", "times: 7");
    let world = disk(&cup).load(&["base"]).unwrap();
    let cup = world.tournaments.values().next().unwrap();
    let spring = cup.splits.get(&key("spring")).unwrap();
    let Play::RoundRobin(regular) = &spring.stages.all().get(&key("regular")).unwrap().play else {
        panic!("{spring:?}");
    };
    let dates = regular.match_days(2).into_iter().map(|day| day.date.day());
    assert_eq!(dates.collect::<Vec<_>>(), [16, 17, 18, 19, 20, 21, 22]);
}

#[test]
fn a_tournament_can_have_a_logo() {
    let with_logo = CUP.replace("region: ", "logo: \"cup.svg\", region: ");
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"/>"#;
    let world = disk(&with_logo)
        .write("base/cup.svg", svg)
        .load(&["base"])
        .unwrap();
    let logos: Vec<&str> = world
        .tournament_logos
        .values()
        .map(|logo| logo.0.as_str())
        .collect();
    assert_eq!(logos, [svg]);

    let missing = Reason::Picture(BadPicture::Missing("cup.svg".to_owned()));
    let found = problem("region: ", "logo: \"cup.svg\", region: ");
    assert_eq!(found, (at(1, 34), None, missing));
}

// spec: COMP-010
#[test]
fn a_problem_points_at_its_stage() {
    let missing = Reason::Stage(BadStage::NoSuchStage(key("playoffs")));
    let found = problem("stage: \"regular\"", "stage: \"playoffs\"");
    assert_eq!(found, (at(15, 18), None, missing));

    let free_day = Reason::Stage(BadStage::StartsOnFreeDay);
    let found = problem("2027-01-16", "2027-01-15");
    assert_eq!(found, (at(10, 20), None, free_day));
}

#[test]
fn a_problem_names_its_field() {
    let found = problem("[Saturday, Sunday]", "[]");
    let days = Some("RoundRobin.days".to_owned());
    assert_eq!(found, (at(10, 20), days, Reason::BadWeekdays));

    let game = r#""one": (date: "2027-01-23", best_of: 5, sides: (Seed(1), Seed(2))),"#;
    let matches = Some("Bracket.matches".to_owned());
    let found = problem(game, "");
    assert_eq!(found, (at(15, 18), matches.clone(), Reason::Empty));
    let twice = Reason::Repeated("one".to_owned());
    let found = problem(game, &format!("{game} {game}"));
    assert_eq!(found, (at(15, 18), matches, twice));
}

#[test]
fn values_follow_their_rules() {
    let not_allowed = |rule, found: &str| Reason::NotAllowed {
        rule,
        found: found.to_owned(),
    };
    let (_, field, reason) = problem("times: 2", "times: 0");
    let count = Rule::Count { least: 1, most: 64 };
    assert_eq!(field.as_deref(), Some("RoundRobin.times"));
    assert_eq!(reason, not_allowed(count, "0"));
    let (_, field, reason) = problem("best_of: 5", "best_of: 4");
    assert_eq!(field.as_deref(), Some("Bracket.matches.one.best_of"));
    assert_eq!(reason, not_allowed(Rule::BestOf { most: 7 }, "4"));
    let (place, _, reason) = problem("\"spring\"", "\"Spring\"");
    assert_eq!(
        (place, reason),
        (at(7, 6), not_allowed(Rule::Key, "Spring"))
    );
    let (_, _, reason) = problem("tournament:cup", "team:cup");
    assert_eq!(reason, not_allowed(Rule::TournamentId, "team:cup"));
}

#[test]
fn a_key_is_there_once() {
    let twice = "\"regular\": RoundRobin(name: \"A\", starts: \"2027-01-16\", days: [Saturday], \
                 matches_a_day: 1, times: 1, best_of: 1), \"final\": Bracket(";
    let (place, _, reason) = problem("\"final\": Bracket(", twice);
    assert_eq!(place, at(15, 9));
    assert_eq!(reason, Reason::Repeated("regular".to_owned()));
}

#[test]
fn a_tournament_has_something_in_it() {
    let (start, end) = (CUP.find("splits: {").unwrap(), CUP.rfind("\n)})").unwrap());
    let found = problem(&CUP[start..end], "splits: {}");
    let splits = Some("splits".to_owned());
    assert_eq!(found, (at(1, 34), splits, Reason::Empty));
}

#[test]
fn teams_are_real_and_there_once() {
    let missing = |id: &str| Reason::NoSuchThing(id.to_owned());
    let found = problem("team:chaleira", "team:nobody");
    let teams = Some("teams".to_owned());
    assert_eq!(found, (at(5, 26), teams.clone(), missing("team:nobody")));
    let found = problem("region:brazil", "region:moon");
    let region = Some("region".to_owned());
    assert_eq!(found, (at(4, 11), region, missing("region:moon")));

    let twice = Reason::Repeated("team:jacare".to_owned());
    let found = problem("team:chaleira", "team:jacare");
    assert_eq!(found, (at(5, 11), teams, twice));
}

#[test]
fn every_broken_part_is_reported() {
    let cup = CUP
        .replace("starts: ", "start: ")
        .replace("name: \"Final\"", "name: \"\"");
    let problems = disk(&cup).load(&["base"]).unwrap_err();
    let lines: Vec<_> = problems
        .iter()
        .map(|problem| problem.place.unwrap().line)
        .collect();
    assert_eq!(lines, [12, 16]);
}
