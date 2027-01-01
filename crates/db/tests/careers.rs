// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The folder with every save.

#[cfg(test)]
mod small;

use std::collections::BTreeMap;
use std::path::Path;
use std::{fs, io};

use app::{BrokenSave, Careers, NotSaved, Now, Save, first_draws};
use db::{Beginning, SaveFile, Saves, Stamp};
use small::{coach, drawn, now, world};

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
    saves.begin(&world(), &coach(), &drawn(), &now)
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

#[test]
fn a_new_career_has_a_calendar() {
    let home = tempfile::tempdir().unwrap();
    let saves = Saves::resume(home.path().to_owned(), || stamp(1, 100));
    begin(&saves, "team:us").unwrap();
    let draws = first_draws(&world(), 7);
    let first = &draws[0];
    let kept = saves
        .ask(|save| save.matches(&first.id.tournament, &first.id.split))
        .unwrap()
        .unwrap();
    let kept: Vec<_> = kept.into_iter().map(|one| one.game).collect();
    let of_first = draws
        .iter()
        .filter(|one| one.id.tournament == first.id.tournament);
    let expected: Vec<_> = of_first.map(|one| one.game.clone()).collect();
    assert_eq!(kept, expected);
}

/// The numbers are when each career was made, in the order of the files' names.
// spec: GAME-006
#[test]
fn the_game_resumes_the_save_that_was_made_last() {
    let resumed = |made: [i64; 3]| {
        let home = tempfile::tempdir().unwrap();
        for (career, made) in (1..).zip(made) {
            let path = home.path().join(format!("{career}.sqlite"));
            let stamp = stamp(career, made).unwrap();
            let beginning = Beginning {
                stamp,
                coach: &coach(),
                picture: &drawn(),
                now: &now(),
                draws: &[],
                characters: &BTreeMap::new(),
            };
            SaveFile::create(&path, &world(), beginning).unwrap();
        }
        let saves = Saves::resume(home.path().to_owned(), || stamp(9, 9));
        let career = saves.ask(|save| Ok(save.stamp()?.career));
        career.unwrap().unwrap()
    };
    assert_eq!(resumed([300, 100, 200]), 1);
    assert_eq!(resumed([100, 300, 200]), 2);
    assert_eq!(resumed([100, 200, 300]), 3);
    // Two at the same time go by name, so the answer is the same on every system.
    assert_eq!(resumed([100, 300, 300]), 2);
}

#[test]
fn a_folder_that_can_not_be_read_is_not_an_empty_one() {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join("saves");
    fs::write(&file, "").unwrap();
    assert!(team(&Saves::resume(file, || stamp(1, 1))).is_err());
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
    assert_eq!(team(&saves), Ok(None));

    // Only the game names a file like this, so it was a save.
    fs::write(folder.join("00000000000000ff-5.sqlite"), "Half a save.").unwrap();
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
