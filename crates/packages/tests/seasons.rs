// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Plays whole seasons of the base world.

#[cfg(test)]
#[expect(dead_code, reason = "each test file uses a part of it")]
mod disk;
#[cfg(test)]
mod memory;

use std::collections::BTreeSet;
use std::path::PathBuf;

use app::{
    DueMatch, KeptMatch, MatchId, Save, Seasons, World, WorldSource, go_on, play_match,
    tournament_page,
};
use domain::{Key, Play, Score, TeamId, TournamentId};

use disk::{Disk, needs_base};
use memory::Memory;

const LEAGUE: &str = "tournament:cbloko";
const SEASONS: u16 = 3;

#[cfg(test)]
fn base() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content/base")
}

#[cfg(test)]
fn world() -> World {
    packages::Folders(vec![base()]).load().unwrap()
}

/// Three whole seasons of a user who only plays and never answers anyone.
#[cfg(test)]
fn play(world: World, seed: u64) -> Memory {
    let team = world.teams.keys().next().unwrap().to_string();
    let career = Memory::begin(world, &team, seed);
    let left: Vec<u32> = (1..10_000).collect();
    let mut season = 1;
    // It stops at least once a week, so this is more than enough.
    for _ in 0..3000 {
        go_on(&career, &left).unwrap();
        let now = career.0.borrow_mut().season().unwrap();
        if now > season {
            season = now;
            nobody_has_played(&career);
        }
        if now > SEASONS {
            return career;
        }
        play_match(&career).unwrap();
    }
    panic!("season {season} never ends");
}

/// A new season begins with an empty table.
#[cfg(test)]
fn nobody_has_played(career: &Memory) {
    let page = tournament_page(&mut *career.0.borrow_mut(), LEAGUE, None).unwrap();
    let page = page.unwrap();
    assert_eq!(page.split, "cup");
    let table = page.stages[0].round_robin.as_ref().unwrap();
    let lines = table.table.iter().flat_map(|group| &group.lines);
    let lines: Vec<(u32, u32)> = lines.map(|line| (line.won, line.lost)).collect();
    assert_eq!(lines, [(0, 0); 8]);
}

#[cfg(test)]
fn results(career: &Memory) -> Vec<(DueMatch, Option<Score>)> {
    career.0.borrow().matches.clone()
}

#[cfg(test)]
fn matches(career: &Memory, tournament: &str, split: &str, season: u16) -> Vec<KeptMatch> {
    let id = tournament.parse().unwrap();
    let split = Key::new(split).unwrap();
    let mut save = career.0.borrow_mut();
    save.season_matches(&id, &split, season).unwrap()
}

/// The winner and the loser of the last match of a split.
#[cfg(test)]
fn finalists(career: &Memory, tournament: &str, split: &str, season: u16) -> [TeamId; 2] {
    let final_match = matches(career, tournament, split, season).pop().unwrap();
    let (first, second) = final_match.game.teams;
    let (won, lost) = final_match.score.unwrap().games();
    if won > lost {
        [first, second]
    } else {
        [second, first]
    }
}

/// Each team plays in a table, and every match of a bracket is there.
#[cfg(test)]
fn has_every_match(play: &Play, own: &[&KeptMatch], teams: &BTreeSet<&TeamId>, name: &str) {
    let round_robin = match play {
        Play::RoundRobin(round_robin) => round_robin,
        Play::Bracket(bracket) => {
            assert_eq!(own.len(), bracket.matches.iter().count(), "{name}");
            return;
        }
    };
    let days = round_robin.match_days(teams.len());
    let least: usize = days.iter().map(|day| day.pairs.len()).sum();
    // A tie can need more.
    assert!(own.len() >= least, "{name}");
    let plays = own.iter().map(|one| &one.game.teams);
    let plays: BTreeSet<&TeamId> = plays.flat_map(|(a, b)| [a, b]).collect();
    assert_eq!(plays, *teams, "{name}");
}

// spec: COMP-009
#[test]
fn every_season_of_the_base_world_has_its_matches() {
    let world = world();
    let seasons = Seasons::new(world.start.season());
    let league: TournamentId = LEAGUE.parse().unwrap();
    let rules = world.tournaments[&league].clone();
    let teams: BTreeSet<&TeamId> = rules.teams.as_slice().iter().collect();
    let career = play(world, 7);
    for season in 1..=SEASONS {
        let rules = rules.clone().moved(seasons.weeks_to(season));
        for (split, one) in rules.splits.iter() {
            let all = matches(&career, LEAGUE, &split.to_string(), season);
            for (key, stage) in one.stages.all().iter() {
                let own: Vec<_> = all.iter().filter(|one| one.stage == *key).collect();
                let name = format!("{split}/{key} in season {season}");
                has_every_match(&stage.play, &own, &teams, &name);
                assert!(own.iter().all(|one| one.score.is_some()), "{name}");
                let days = own.iter().map(|one| one.game.date);
                let span = one.stages.span(key).unwrap();
                assert_eq!(days.clone().min(), Some(span.starts), "{name}");
                assert_eq!(days.clone().max(), Some(span.ends), "{name}");
                assert!(
                    days.into_iter().all(|day| seasons.on(day) == season),
                    "{name}"
                );
            }
        }
    }
    let first = |season| {
        let all = matches(&career, LEAGUE, "cup", season);
        all[0].game.date.to_string()
    };
    assert_eq!(
        [1, 2, 3, 4].map(first),
        ["2027-01-16", "2028-01-15", "2029-01-13", "2030-01-19"]
    );
}

#[test]
fn the_same_seed_has_the_same_years() {
    let career = play(world(), 7);
    let first = results(&career);
    assert_eq!(results(&play(world(), 7)), first);
    assert_ne!(results(&play(world(), 8)), first);
    // And no year is like another.
    let of_season = |season| {
        let all = first.iter().filter(|(due, _)| due.id.season == season);
        let all = all.map(|(due, score)| {
            let MatchId {
                split,
                stage,
                number,
                ..
            } = due.id.clone();
            (split, stage, number, due.game.teams.clone(), *score)
        });
        all.collect::<Vec<_>>()
    };
    assert_ne!(of_season(1), of_season(2));
    assert_ne!(of_season(2), of_season(3));
}

/// An event for the two best teams of the first split.
const EVENT: &str = r#"(tournaments: {"tournament:open": (
  name: "Open",
  teams: [],
  splits: {
    "only": (
      name: "Open",
      stages: {
        "final": Bracket(
          name: "Final",
          teams: [Places(tournament: "tournament:cbloko", split: "cup", from: 1, to: 2)],
          matches: {
            "one": (date: "2027-03-13", best_of: 5, sides: (Seed(1), Seed(2))),
          },
          ranking: [Winner("one"), Loser("one")],
        ),
      },
    ),
  },
)})"#;

// spec: COMP-001
#[test]
fn a_league_fills_an_event_every_season() {
    let disk = Disk::new()
        .write("mod/manifest.ron", needs_base("0.1.0"))
        .write("mod/open.ron", EVENT);
    let world = packages::Folders(vec![base(), disk.folder("mod")]).load();
    let career = play(world.unwrap(), 3);
    for (season, day) in (1..).zip(["2027-03-13", "2028-03-11", "2029-03-10"]) {
        let all = matches(&career, "tournament:open", "only", season);
        let [only] = &all[..] else {
            panic!("{all:?}");
        };
        let (first, second) = only.game.teams.clone();
        assert_eq!([first, second], finalists(&career, LEAGUE, "cup", season));
        assert_eq!(only.game.date.to_string(), day);
        assert!(only.score.is_some());
    }
}
