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

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use app::{Careers, NotMoved, Now, Save, SaveName, Step, Timeline, go_on, play_match};
use db::{Saves, Stamp};
use domain::{Morale, Name, PlayerId};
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
    go_on(&saves).unwrap();
    let two_days = [
        "first 2027-01-14",
        "automatic 2027-01-15",
        "automatic 2027-01-16",
    ];
    assert_eq!(kept(&saves), two_days);
    play_match(&saves).unwrap();
    go_on(&saves).unwrap();
    play_match(&saves).unwrap();
    go_on(&saves).unwrap();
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
    go_on(&saves).unwrap();
    let name = Name::new("Before the derby").unwrap();
    saves.rename("0000000000000001-101.sqlite", &name).unwrap();
    play_match(&saves).unwrap();
    go_on(&saves).unwrap();
    play_match(&saves).unwrap();
    go_on(&saves).unwrap();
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
    go_on(&saves).unwrap();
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
        for _ in 0..4 {
            go_on(saves).unwrap();
            play_match(saves).unwrap();
        }
        scores(saves)
    };
    let played = play(&saves);
    assert!(played.iter().all(Option::is_some));
    saves.load("0000000000000001-100.sqlite").unwrap();
    assert!(scores(&saves).iter().all(Option::is_none));
    assert_eq!(play(&saves), played);
    // The career that goes on is the newest, although the clock never moved.
    let day = today(&saves);
    drop(saves);
    assert_eq!(today(&Saves::resume(home.path().to_owned(), stamp)), day);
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
            let step = Step {
                today: today.tomorrow().unwrap(),
                results: Vec::new(),
                morale: BTreeMap::new(),
            };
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
    assert_eq!(go_on(&saves), Ok(()));
    assert_eq!(play_match(&saves), Ok(()));
    assert_eq!(kept(&saves), [""; 0]);
}

#[test]
fn a_step_that_is_not_kept_leaves_the_career_where_it_was() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path(), "2027-01-15");
    drop(saves);
    let saves = folder::resume(home.path());
    assert_eq!(go_on(&saves), Err(NotMoved::Refused));
    assert_eq!(folder::in_progress(&saves), Ok(Some(CAREER)));
    assert_eq!(today(&saves), "2027-01-15");
    assert_eq!(kept(&saves), ["first 2027-01-15"]);
    let files = std::fs::read_dir(home.path()).unwrap();
    assert_eq!(files.count(), 1);
}

#[cfg(test)]
fn morale(saves: &Saves) -> BTreeMap<PlayerId, Morale> {
    saves.ask(Save::morale).unwrap().unwrap()
}

#[cfg(test)]
/// Stays on the same day, and changes how one player feels.
fn change_morale(saves: &Saves, player: &str, points: i64) -> Result<(), NotMoved> {
    let change: BTreeMap<PlayerId, Morale> =
        [(player.parse().unwrap(), Morale::new(points).unwrap())].into();
    let mut is_done = false;
    saves.advance(&mut |save| {
        let step = Step {
            today: save.now()?.today,
            results: Vec::new(),
            morale: change.clone(),
        };
        Ok((!std::mem::replace(&mut is_done, true)).then_some(step))
    })
}

#[test]
fn a_save_keeps_how_each_player_feels() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path(), "2027-01-15");
    assert_eq!(morale(&saves), BTreeMap::new());
    change_morale(&saves, "player:a", 64).unwrap();
    let changed = [("player:a".parse().unwrap(), Morale::new(64).unwrap())].into();
    assert_eq!(morale(&saves), changed);
    drop(saves);
    let saves = Saves::resume(home.path().to_owned(), stamp);
    assert_eq!(morale(&saves), changed);
    change_morale(&saves, "player:a", 50).unwrap();
    assert_eq!(morale(&saves), BTreeMap::new());
}

#[test]
fn the_morale_of_someone_else_is_not_kept() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path(), "2027-01-15");
    let problem = change_morale(&saves, "player:nobody", 64);
    assert_eq!(problem, Err(NotMoved::Refused));
    assert_eq!(kept(&saves), ["first 2027-01-15"]);
}

#[test]
fn a_damaged_morale_is_named() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path(), "2027-01-15");
    tamper(
        &home.path().join("0000000000000001-100.sqlite"),
        "UPDATE players SET morale = 101 WHERE id = 'player:a'",
    );
    let problem = saves.ask(Save::morale).unwrap_err();
    let detail = "`101` can't be the morale of player:a";
    assert!(problem.detail.contains(detail), "{}", problem.detail);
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
