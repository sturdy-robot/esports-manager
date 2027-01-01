// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the user can do with the saves they have.

#[cfg(test)]
mod small;

use std::fs;
use std::path::Path;

use app::{BrokenSave, KeptSave, NotSaved, Save, SaveName, SavedPackage};
use db::{Beginning, SaveFile, Saves, Stamp};
use diesel::connection::SimpleConnection;
use diesel::{Connection, SqliteConnection};
use domain::Name;
use small::{coach, drawn, now, world};

const FIRST: &str = "1.sqlite";

/// Makes a folder where each career has one save, in the order they were made.
#[cfg(test)]
fn folder_with(careers: &[u64]) -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    for (made, career) in (1..).zip(careers) {
        let beginning = Beginning {
            stamp: Stamp {
                career: *career,
                seed: 7,
                made,
            },
            coach: &coach(),
            picture: &drawn(),
            now: &now(),
        };
        let file = home.path().join(name(*career));
        SaveFile::create(&file, &world(), beginning).unwrap();
    }
    home
}

fn name(career: u64) -> String {
    format!("{career}.sqlite")
}

fn resume(folder: &Path) -> Saves {
    Saves::resume(folder.to_owned(), || Err(std::io::Error::other("no time")))
}

fn in_progress(saves: &Saves) -> Result<Option<u64>, BrokenSave> {
    saves.ask(|save| Ok(save.stamp()?.career))
}

#[cfg(test)]
fn tamper(file: &Path, sql: &str) {
    let mut connection = SqliteConnection::establish(file.to_str().unwrap()).unwrap();
    connection
        .batch_execute(&format!("PRAGMA foreign_keys = OFF; {sql}"))
        .unwrap();
}

#[cfg(test)]
fn ids(saves: &Saves) -> Vec<String> {
    let list = saves.list().unwrap();
    list.into_iter().map(|save| save.id).collect()
}

// spec: GAME-018
#[test]
fn the_list_says_what_each_save_is() {
    let home = folder_with(&[3]);
    let KeptSave { id, summary } = resume(home.path()).list().unwrap().remove(0);
    let summary = summary.unwrap();
    assert_eq!(id, "3.sqlite");
    assert_eq!((summary.career, summary.made), (3, 1));
    assert_eq!(summary.name, SaveName::FirstDay);
    assert_eq!(summary.coach, coach().name);
    assert_eq!((summary.today, summary.team_id), (now().today, now().team));
    let world = world();
    assert_eq!(Some(&summary.team), world.teams.get(&now().team));
    assert_eq!(summary.logo.as_ref(), world.logos.get(&now().team));
    let packages: Vec<_> = world
        .packages
        .into_iter()
        .map(|package| SavedPackage {
            id: package.id,
            title: package.title,
            version: package.version,
        })
        .collect();
    assert_eq!(summary.world, packages);
}

#[test]
fn a_folder_that_is_not_there_has_no_saves() {
    let home = tempfile::tempdir().unwrap();
    assert_eq!(resume(&home.path().join("saves")).list(), Ok(Vec::new()));
    let file = home.path().join("a file");
    fs::write(&file, "").unwrap();
    assert!(resume(&file).list().is_err());
}

/// If this fails, careers that players already have can't be opened.
#[test]
fn the_words_for_kinds_of_saves_never_change() {
    let home = folder_with(&[1]);
    let own = SaveName::Own(Name::new("Derby").unwrap());
    for (sql, name) in [
        ("kind = 'first_day'", SaveName::FirstDay),
        ("kind = 'automatic'", SaveName::Automatic),
        ("kind = 'named', name = 'Derby'", own),
    ] {
        tamper(&home.path().join(FIRST), &format!("UPDATE stamp SET {sql}"));
        let save = resume(home.path()).list().unwrap().remove(0);
        assert_eq!(save.summary.unwrap().name, name);
    }
}

#[test]
fn a_value_in_the_list_that_the_game_never_writes_is_named() {
    for (change, detail) in [
        (
            "UPDATE stamp SET kind = 'best'",
            "`best` can't be the kind of the save",
        ),
        (
            "UPDATE stamp SET kind = 'named', name = ' '",
            "` ` can't be the name of the save",
        ),
        (
            "UPDATE packages SET id = 'base' WHERE place = 1",
            "`base` can't be the package of the world",
        ),
        (
            "UPDATE packages SET title = ''",
            "`` can't be the name of package:",
        ),
        (
            "UPDATE packages SET version = '1'",
            "`1` can't be the version of package:",
        ),
        (
            "UPDATE career SET today = 'soon'",
            "`soon` can't be the day of the career",
        ),
    ] {
        let home = folder_with(&[1]);
        tamper(&home.path().join(FIRST), change);
        let saves = resume(home.path());
        let problem = saves.list().unwrap().remove(0).summary.unwrap_err();
        assert!(problem.detail.contains(detail), "{}", problem.detail);
    }
}

/// The first version of the game can still change its only migration, so saves
/// of development builds can lack a column.
#[test]
fn a_save_without_our_columns_is_listed_and_can_be_deleted() {
    let home = folder_with(&[1]);
    let file = home.path().join(FIRST);
    tamper(
        &file,
        "ALTER TABLE stamp RENAME TO old;
         CREATE TABLE stamp AS SELECT id, career, seed, made FROM old;
         DROP TABLE old",
    );
    let saves = resume(home.path());
    let problem = saves.list().unwrap().remove(0).summary.unwrap_err();
    assert!(problem.detail.contains("no such column"), "{problem:?}");
    saves.delete(&[FIRST.to_owned()]).unwrap();
    assert!(!file.exists());
}

// spec: GAME-022
#[test]
fn a_file_of_another_program_is_not_ours() {
    let home = folder_with(&[1]);
    let songs = home.path().join("songs.sqlite");
    tamper(&songs, "CREATE TABLE songs (name TEXT)");
    let saves = resume(home.path());
    assert_eq!(ids(&saves), ["1.sqlite"]);
    assert!(saves.load("songs.sqlite").is_err());
    saves.delete(&["songs.sqlite".to_owned()]).unwrap();
    assert!(songs.exists());
}

#[test]
fn a_save_that_lost_its_first_bytes_is_still_ours() {
    for (file, is_ours) in [
        ("00000000000000ff-1798675200000.sqlite", true),
        ("00000000000000ff-1798675200000-2.sqlite", true),
        ("00000000000000ff-soon.sqlite", false),
        ("0000000000000ff-1798675200000.sqlite", false),
        ("the best of 2026-5.sqlite", false),
        ("000000000000song-5.sqlite", false),
    ] {
        let home = tempfile::tempdir().unwrap();
        fs::write(home.path().join(file), "Half a save.").unwrap();
        assert_eq!(!ids(&resume(home.path())).is_empty(), is_ours, "{file}");
    }
}

#[test]
fn a_loaded_save_is_the_career_in_progress() {
    let home = folder_with(&[1, 2]);
    let saves = resume(home.path());
    assert_eq!(in_progress(&saves), Ok(Some(2)));
    saves.load("1.sqlite").unwrap();
    assert_eq!(in_progress(&saves), Ok(Some(1)));
}

// spec: GAME-021
#[test]
fn a_damaged_save_changes_nothing_when_it_loads() {
    let home = folder_with(&[1, 2]);
    tamper(
        &home.path().join(FIRST),
        "UPDATE moba_players SET kiting = 0",
    );
    let saves = resume(home.path());
    assert!(saves.list().unwrap().remove(0).summary.is_ok());
    let problem = saves.load("1.sqlite").unwrap_err();
    assert!(problem.detail.contains("skill of player:"), "{problem:?}");
    assert_eq!(in_progress(&saves), Ok(Some(2)));
}

/// An id is a name in the list, and never a way to another folder.
#[test]
fn an_id_can_not_leave_the_folder() {
    let home = folder_with(&[1]);
    let saves_folder = home.path().join("saves");
    fs::create_dir(&saves_folder).unwrap();
    let saves = resume(&saves_folder);
    let outside = home.path().join(FIRST);
    for id in ["../1.sqlite", outside.to_str().unwrap()] {
        assert!(saves.load(id).is_err());
        assert!(saves.rename(id, &Name::new("Mine").unwrap()).is_err());
        saves.delete(&[id.to_owned()]).unwrap();
        assert!(outside.exists());
    }
}

// spec: GAME-019
#[test]
fn a_named_save_is_not_automatic_any_more() {
    let home = folder_with(&[1]);
    let file = home.path().join(FIRST);
    tamper(&file, "UPDATE stamp SET kind = 'automatic'");
    let saves = resume(home.path());
    let name = Name::new("Before the derby").unwrap();
    // It is also the save in progress, which stays open.
    saves.rename("1.sqlite", &name).unwrap();
    let summary = saves.list().unwrap().remove(0).summary.unwrap();
    assert_eq!(summary.name, SaveName::Own(name.clone()));
    assert_eq!(in_progress(&saves), Ok(Some(1)));
    assert_eq!(saves.ask(Save::now), Ok(Some(now())));
    assert_eq!(saves.rename("2.sqlite", &name), Err(NotSaved::Refused));
}

// spec: GAME-020
#[test]
fn without_its_saves_a_career_is_gone_and_the_newest_left_goes_on() {
    let home = folder_with(&[1, 2, 3]);
    let saves = resume(home.path());
    saves.load("1.sqlite").unwrap();
    saves.delete(&["2.sqlite".to_owned()]).unwrap();
    assert_eq!(ids(&saves), ["1.sqlite", "3.sqlite"]);
    // The one in progress is still there, so it goes on.
    assert_eq!(in_progress(&saves), Ok(Some(1)));
    // One that is already gone is no problem.
    saves
        .delete(&["1.sqlite".to_owned(), "2.sqlite".to_owned()])
        .unwrap();
    assert_eq!(in_progress(&saves), Ok(Some(3)));
    saves.delete(&["3.sqlite".to_owned()]).unwrap();
    assert_eq!(in_progress(&saves), Ok(None));
    assert_eq!(fs::read_dir(home.path()).unwrap().count(), 0);
}

#[test]
fn a_damaged_save_can_be_deleted_and_then_says_nothing_more() {
    let home = folder_with(&[]);
    let file = "00000000000000ff-5.sqlite";
    fs::write(home.path().join(file), "Half a save.").unwrap();
    let saves = resume(home.path());
    assert!(in_progress(&saves).is_err());
    saves.delete(&[file.to_owned()]).unwrap();
    assert_eq!(in_progress(&saves), Ok(None));
}

/// A folder with the name of a save stands in for a file that the system keeps.
#[test]
fn a_save_that_can_not_be_deleted_says_why() {
    let home = folder_with(&[1]);
    let stuck = "00000000000000ff-5.sqlite";
    fs::create_dir(home.path().join(stuck)).unwrap();
    let saves = resume(home.path());
    let problem = saves.delete(&[stuck.to_owned()]).unwrap_err();
    assert!(problem.detail.contains("can't delete"), "{problem:?}");
    assert_eq!(in_progress(&saves), Ok(Some(1)));
}
