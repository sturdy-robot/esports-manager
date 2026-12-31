// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The folder with every save.

#[cfg(test)]
mod small;

use std::path::Path;
use std::{fs, io};

use app::{BrokenSave, Careers, NotSaved, Now, Save};
use db::{SaveFile, Saves, Stamp};
use small::{coach, now, world};

#[expect(clippy::unnecessary_wraps, reason = "asking the system can fail")]
const fn stamp(career: u64, made: i64) -> io::Result<Stamp> {
    Ok(Stamp {
        career,
        seed: 7,
        made,
    })
}

#[cfg(test)]
fn begin(saves: &Saves, team: &str) -> Result<(), NotSaved> {
    let now = Now {
        team: team.parse().unwrap(),
        ..now()
    };
    saves.begin(&world(), &coach(), &now)
}

fn team(saves: &Saves) -> Result<Option<String>, BrokenSave> {
    saves.ask(|save| Ok(save.now()?.team.to_string()))
}

#[test]
fn a_new_career_is_the_one_in_progress_and_stays_after_a_restart() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("data/saves");
    let saves = Saves::resume(folder.clone(), || stamp(1, 100));
    assert_eq!(team(&saves), Ok(None));
    begin(&saves, "team:us").unwrap();
    assert_eq!(team(&saves), Ok(Some("team:us".to_owned())));
    drop(saves);
    let saves = Saves::resume(folder, || stamp(2, 200));
    assert_eq!(team(&saves), Ok(Some("team:us".to_owned())));
}

/// The career that was made last has the first name in the folder.
// spec: GAME-006
#[test]
fn the_game_resumes_the_save_that_was_made_last() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().to_owned();
    let make = |stamp: fn() -> io::Result<Stamp>, team| {
        begin(&Saves::resume(folder.clone(), stamp), team).unwrap();
    };
    make(|| stamp(1, 300), "team:them");
    make(|| stamp(2, 100), "team:us");
    make(|| stamp(3, 200), "team:us");
    let saves = Saves::resume(folder.clone(), || stamp(4, 400));
    assert_eq!(team(&saves), Ok(Some("team:them".to_owned())));
}

#[test]
fn a_file_that_is_not_a_save_does_not_hide_the_others() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().to_owned();
    fs::write(folder.join("notes.txt"), "Buy more keyboards.").unwrap();
    assert_eq!(
        team(&Saves::resume(folder.clone(), || stamp(1, 1))),
        Ok(None)
    );

    fs::write(folder.join("zzz.sqlite"), "Buy more keyboards.").unwrap();
    let saves = Saves::resume(folder.clone(), || stamp(1, 1));
    let problem = team(&saves).unwrap_err();
    assert!(
        problem.detail.contains("isn't a save of this game"),
        "{problem:?}"
    );

    begin(&saves, "team:us").unwrap();
    assert_eq!(team(&saves), Ok(Some("team:us".to_owned())));
    let saves = Saves::resume(folder, || stamp(1, 1));
    assert_eq!(team(&saves), Ok(Some("team:us".to_owned())));
}

#[test]
fn a_career_that_is_not_kept_leaves_the_old_one_in_progress() {
    let home = tempfile::tempdir().unwrap();
    let saves = Saves::resume(home.path().to_owned(), || stamp(1, 1));
    begin(&saves, "team:us").unwrap();
    // The same career at the same time has the same name.
    assert_eq!(begin(&saves, "team:them"), Err(NotSaved::Refused));
    assert_eq!(team(&saves), Ok(Some("team:us".to_owned())));

    let no_time = Saves::resume(home.path().to_owned(), || Err(io::Error::other("no time")));
    assert_eq!(begin(&no_time, "team:them"), Err(NotSaved::Refused));

    let file = home.path().join("a file");
    fs::write(&file, "").unwrap();
    let nowhere = Saves::resume(file.join("saves"), || stamp(1, 1));
    assert_eq!(begin(&nowhere, "team:us"), Err(NotSaved::Refused));
}

#[test]
fn the_name_of_a_save_says_its_career_and_time() {
    let home = tempfile::tempdir().unwrap();
    let saves = Saves::resume(home.path().to_owned(), || stamp(255, 1_798_675_200_000));
    begin(&saves, "team:us").unwrap();
    let file: &Path = &home.path().join("00000000000000ff-1798675200000.sqlite");
    assert_eq!(SaveFile::open(file).unwrap().stamp().unwrap().career, 255);
}
