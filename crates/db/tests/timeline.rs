// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How a career moves on, and the automatic saves that it leaves.

#[cfg(test)]
mod folder;
#[cfg(test)]
mod small;
#[cfg(test)]
mod tamper;

use std::io;
use std::path::Path;

use app::{
    Careers, KeptMatch, MatchId, NewSeason, NotMoved, Now, Save, SaveName, Step, Timeline, go_on,
    play_match,
};
use db::{Saves, Stamp};
use domain::Name;
use small::{coach, drawn, now, world};
use tamper::tamper;

const CAREER: u64 = 1;

#[expect(clippy::unnecessary_wraps, reason = "asking the system can fail")]
const fn stamp() -> io::Result<Stamp> {
    Ok(Stamp {
        career: CAREER,
        seed: 7,
        made: 100,
    })
}

#[cfg(test)]
/// A new career that begins on this day. The clock always says the same.
fn career(folder: &Path, today: &str) -> Saves {
    let saves = Saves::resume(folder.to_owned(), stamp);
    let now = Now {
        today: today.parse().unwrap(),
        ..now()
    };
    saves.begin(&world(), &coach(), &drawn(), &now).unwrap();
    saves
}

#[cfg(test)]
fn today(saves: &Saves) -> String {
    let now = saves.ask(Save::now).unwrap().unwrap();
    now.today.to_string()
}

#[cfg(test)]
/// The kind and the day of each save, from the oldest to the newest.
fn kept(saves: &Saves) -> Vec<String> {
    let mut all: Vec<_> = saves
        .list()
        .unwrap()
        .into_iter()
        .map(|kept| kept.summary.unwrap())
        .collect();
    all.sort_by_key(|summary| summary.made);
    all.iter()
        .map(|summary| {
            let kind = match &summary.name {
                SaveName::FirstDay => "first".to_owned(),
                SaveName::Automatic => "automatic".to_owned(),
                SaveName::Own(name) => name.to_string(),
            };
            format!("{kind} {}", summary.today)
        })
        .collect()
}

#[cfg(test)]
/// The games of each match in the first split of the league, if it is over.
fn scores(saves: &Saves) -> Vec<Option<(u8, u8)>> {
    let league = "tournament:league".parse().unwrap();
    let split = domain::Key::new("winter").unwrap();
    let matches = saves.ask(|save| save.matches(&league, &split));
    let matches = matches.unwrap().unwrap();
    matches
        .iter()
        .map(|one| one.score.map(domain::Score::games))
        .collect()
}

// spec: GAME-002
// spec: GAME-018
#[test]
fn only_three_automatic_saves_remain() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path(), "2027-01-14");
    go_on(&saves, &[]).unwrap();
    let two_days = [
        "first 2027-01-14",
        "automatic 2027-01-15",
        "automatic 2027-01-16",
    ];
    assert_eq!(kept(&saves), two_days);
    play_match(&saves).unwrap();
    go_on(&saves, &[]).unwrap();
    play_match(&saves).unwrap();
    go_on(&saves, &[]).unwrap();
    let last = [
        "first 2027-01-14",
        "automatic 2027-01-21",
        "automatic 2027-01-22",
        "automatic 2027-01-23",
    ];
    assert_eq!(kept(&saves), last);
}

#[test]
fn a_named_save_and_another_career_stay() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path(), "2027-01-15");
    let other = home.path().join("0000000000000002-1.sqlite");
    let first = home.path().join("0000000000000001-100.sqlite");
    std::fs::copy(first, &other).unwrap();
    tamper(
        &other,
        "UPDATE stamp SET career = 2, made = 1, kind = 'automatic'",
    );
    go_on(&saves, &[]).unwrap();
    let name = Name::new("Before the derby").unwrap();
    saves.rename("0000000000000001-101.sqlite", &name).unwrap();
    play_match(&saves).unwrap();
    go_on(&saves, &[]).unwrap();
    play_match(&saves).unwrap();
    go_on(&saves, &[]).unwrap();
    let all = [
        "automatic 2027-01-15",
        "first 2027-01-15",
        "Before the derby 2027-01-16",
        "automatic 2027-01-21",
        "automatic 2027-01-22",
        "automatic 2027-01-23",
    ];
    assert_eq!(kept(&saves), all);
}

#[test]
fn a_day_keeps_one_automatic_save_as_it_was_last() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path(), "2027-01-15");
    go_on(&saves, &[]).unwrap();
    assert!(scores(&saves).iter().all(Option::is_none));
    play_match(&saves).unwrap();
    assert_eq!(kept(&saves), ["first 2027-01-15", "automatic 2027-01-16"]);
    let played = scores(&saves);
    assert!(played[0].is_some());
    assert!(played[1..].iter().all(Option::is_none));
    // It is the one that goes on after a restart.
    drop(saves);
    let saves = Saves::resume(home.path().to_owned(), stamp);
    assert_eq!(today(&saves), "2027-01-16");
    assert_eq!(scores(&saves), played);
}

// spec: COMP-014
#[test]
fn from_the_first_day_everything_happens_again() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path(), "2027-01-15");
    let play = |saves: &Saves| {
        for _ in 0..20 {
            go_on(saves, &[]).unwrap();
            play_match(saves).unwrap();
        }
        scores(saves)
    };
    let known = scores(&saves).len();
    let played = play(&saves);
    assert!(played.iter().all(Option::is_some));
    // The later stages became known.
    assert!(played.len() > known);
    saves.load("0000000000000001-100.sqlite").unwrap();
    assert!(scores(&saves).iter().all(Option::is_none));
    assert_eq!(play(&saves), played);
    // The career that goes on is the newest, although the clock never moved.
    let day = today(&saves);
    drop(saves);
    assert_eq!(today(&Saves::resume(home.path().to_owned(), stamp)), day);
}

#[test]
fn the_last_results_of_a_team_start_with_the_newest() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path(), "2027-01-15");
    let last = |most| {
        let team = "team:us".parse().unwrap();
        let results = saves.ask(|save| save.last_results(&team, most));
        let results = results.unwrap().unwrap();
        let days = results.iter().map(|(game, _)| game.date.to_string());
        days.collect::<Vec<String>>()
    };
    assert_eq!(last(3), [""; 0]);
    for _ in 0..3 {
        go_on(&saves, &[]).unwrap();
        play_match(&saves).unwrap();
    }
    // Both teams meet twice on some days.
    let days = ["2027-01-23", "2027-01-23", "2027-01-17", "2027-01-17"];
    assert_eq!(last(4), days);
    assert_eq!(last(2), days[..2]);
    let nobody = "team:nobody".parse().unwrap();
    let results = saves.ask(|save| save.last_results(&nobody, 3));
    assert_eq!(results.unwrap(), Some(Vec::new()));
}

#[test]
fn another_career_opens_only_after_time_stops() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path(), "2027-01-15");
    let mut days = Vec::new();
    std::thread::scope(|scope| {
        let mut plan = |save: &mut dyn Save| {
            let today = save.now()?.today;
            if days.is_empty() {
                scope.spawn(|| saves.load("0000000000000001-100.sqlite").unwrap());
            }
            days.push(today.to_string());
            let step = Step::on(today.tomorrow().unwrap());
            Ok((days.len() < 20).then_some(step))
        };
        saves.advance(&mut plan).unwrap();
    });
    assert_eq!((days.len(), &*days[19]), (20, "2027-02-03"));
    assert_eq!(today(&saves), "2027-01-15");
}

#[test]
fn outside_a_career_nothing_happens() {
    let home = tempfile::tempdir().unwrap();
    let saves = Saves::resume(home.path().to_owned(), stamp);
    assert_eq!(go_on(&saves, &[]), Ok(()));
    assert_eq!(play_match(&saves), Ok(()));
    assert_eq!(kept(&saves), [""; 0]);
}

#[test]
fn a_step_that_is_not_kept_leaves_the_career_where_it_was() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path(), "2027-01-15");
    drop(saves);
    let saves = folder::resume(home.path());
    assert_eq!(go_on(&saves, &[]), Err(NotMoved::Refused));
    assert_eq!(folder::in_progress(&saves), Ok(Some(CAREER)));
    assert_eq!(today(&saves), "2027-01-15");
    assert_eq!(kept(&saves), ["first 2027-01-15"]);
    let files = std::fs::read_dir(home.path()).unwrap();
    assert_eq!(files.count(), 1);
}

#[test]
fn a_damaged_match_is_named() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path(), "2027-01-15");
    for (change, detail) in [
        (
            "number = 0 WHERE number = 1",
            "`0` can't be the number of a match",
        ),
        (
            "number = 1, season = 0 WHERE number = 0",
            "`0` can't be the season of a match",
        ),
    ] {
        tamper(
            &home.path().join("0000000000000001-100.sqlite"),
            &format!("UPDATE matches SET {change}"),
        );
        let day = "2027-01-16".parse().unwrap();
        let problem = saves.ask(|save| save.due_on(day)).unwrap_err();
        assert!(problem.detail.contains(detail), "{}", problem.detail);
    }
}

// spec: COMP-009
#[test]
fn a_save_keeps_every_season() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path(), "2028-01-02");
    let league = "tournament:league".parse().unwrap();
    let event = "tournament:event".parse().unwrap();
    let winter = domain::Key::new("winter").unwrap();
    let read = || {
        let all = saves.ask(|save| {
            let (now, first) = (save.tournament(&league)?, save.season()?);
            let all = save.tournaments()?.remove(&league);
            assert_eq!(all, now);
            Ok((now.unwrap().tournament, first))
        });
        all.unwrap().unwrap()
    };
    let (first, season) = read();
    assert_eq!(season, 1);
    let mut teams = first.teams.as_slice().to_vec();
    teams.reverse();
    let teams = domain::TeamList::new(teams).unwrap();
    let mut game = app::first_draws(&world(), 7)
        .into_iter()
        .find(|one| one.id.tournament == league)
        .unwrap();
    game.id = MatchId {
        season: 2,
        ..game.id
    };
    let mut steps = vec![Step {
        new_season: Some(NewSeason {
            number: 2,
            teams: [(league.clone(), teams.clone()), (event, teams.clone())].into(),
        }),
        new_matches: vec![game.clone()],
        ..Step::on("2028-01-03".parse().unwrap())
    }];
    saves.advance(&mut |_| Ok(steps.pop())).unwrap();
    let (second, season) = read();
    assert_eq!(season, 2);
    assert_eq!(second.teams, teams);
    let expected = domain::Tournament {
        teams,
        ..first.moved(52)
    };
    assert_eq!(second, expected);
    let kept = KeptMatch {
        stage: game.id.stage,
        number: game.id.number,
        game: game.game,
        score: None,
    };
    let now = saves.ask(|save| save.matches(&league, &winter));
    assert_eq!(now.unwrap().unwrap(), [kept]);
    let before = saves.ask(|save| save.season_matches(&league, &winter, 1));
    assert_eq!(before.unwrap().unwrap().len(), 4);
}
