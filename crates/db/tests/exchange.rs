// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Saves that leave the game or come from another device.

#[cfg(test)]
mod folder;
#[cfg(test)]
mod small;
#[cfg(test)]
mod tamper;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use app::{Imported, NotExported, NotImported};
use db::{Beginning, SaveFile, Saves, Stamp};
use folder::{in_progress, resume};
use small::{coach, drawn, now, world};
use tamper::tamper;
use tempfile::TempDir;

const ID: &str = "0000000000000007-5.sqlite";

/// A game with one save, and an empty folder outside it.
#[cfg(test)]
fn game_and_outside() -> (TempDir, Saves, TempDir) {
    let [home, outside] = [0, 1].map(|_| tempfile::tempdir().unwrap());
    let beginning = Beginning {
        stamp: Stamp {
            career: 7,
            seed: 7,
            made: 5,
        },
        coach: &coach(),
        picture: &drawn(),
        now: &now(),
        draws: &[],
        characters: &BTreeMap::new(),
    };
    SaveFile::create(&home.path().join(ID), &world(), beginning).unwrap();
    let saves = resume(home.path());
    (home, saves, outside)
}

#[cfg(test)]
fn names(folder: &Path) -> Vec<PathBuf> {
    let files = fs::read_dir(folder).unwrap();
    let mut names: Vec<_> = files.map(|file| file.unwrap().file_name().into()).collect();
    names.sort();
    names
}

fn imported(save: &str, is_new: bool) -> Imported {
    Imported {
        career: "0000000000000007".to_owned(),
        save: save.to_owned(),
        is_new,
    }
}

// spec: GAME-024
#[test]
fn a_save_goes_to_another_device_and_plays_there() {
    let (home, saves, outside) = game_and_outside();
    let file = outside.path().join("Rafa.sqlite");
    fs::write(&file, "The user agreed to replace this.").unwrap();
    saves.export(ID, &file).unwrap();
    let bytes = fs::read(&file).unwrap();
    assert_eq!(bytes, fs::read(home.path().join(ID)).unwrap());
    assert_eq!(names(outside.path()), [PathBuf::from("Rafa.sqlite")]);

    let other = outside.path().join("other device/saves");
    let there = resume(&other);
    assert_eq!(in_progress(&there), Ok(None));
    assert_eq!(there.import(&file), Ok(imported(ID, true)));
    assert_eq!(names(&other), [PathBuf::from(ID)]);
    // Nothing was in progress, so this one is.
    assert_eq!(in_progress(&there), Ok(Some(7)));
    assert_eq!(fs::read(&file).unwrap(), bytes);
}

// spec: GAME-023
#[test]
fn a_save_that_is_already_there_is_not_copied_again() {
    let (home, saves, outside) = game_and_outside();
    let file = outside.path().join("a.sqlite");
    saves.export(ID, &file).unwrap();
    assert_eq!(saves.import(&file), Ok(imported(ID, false)));
    assert_eq!(names(home.path()), [PathBuf::from(ID)]);
}

// spec: GAME-025
#[test]
fn a_good_copy_comes_back_beside_a_damaged_save() {
    let (home, saves, outside) = game_and_outside();
    let file = outside.path().join("a.sqlite");
    saves.export(ID, &file).unwrap();
    tamper(&home.path().join(ID), "UPDATE moba_players SET kiting = 0");
    let second = "0000000000000007-5-2.sqlite";
    assert_eq!(saves.import(&file), Ok(imported(second, true)));
    assert_eq!(saves.list().unwrap().len(), 2);
    saves.load(second).unwrap();
    assert_eq!(saves.import(&file), Ok(imported(second, false)));
}

#[test]
fn an_import_leaves_the_career_in_progress() {
    let (_home, saves, outside) = game_and_outside();
    let file = outside.path().join("a.sqlite");
    saves.export(ID, &file).unwrap();
    assert_eq!(saves.import(&file), Ok(imported(ID, false)));
    assert_eq!(in_progress(&saves), Ok(Some(7)));

    // The same file as another, newer career.
    tamper(&file, "UPDATE stamp SET career = 8, made = 9");
    let save = "0000000000000008-9.sqlite".to_owned();
    let career = "0000000000000008".to_owned();
    let is_new = true;
    assert_eq!(
        saves.import(&file),
        Ok(Imported {
            career,
            save,
            is_new
        })
    );
    assert_eq!(in_progress(&saves), Ok(Some(7)));
}

#[test]
fn a_damaged_save_can_be_exported_but_not_imported() {
    let (home, saves, outside) = game_and_outside();
    let file = outside.path().join("a.sqlite");
    tamper(&home.path().join(ID), "UPDATE moba_players SET kiting = 0");
    saves.export(ID, &file).unwrap();
    let empty = outside.path().join("saves");
    let problem = resume(&empty).import(&file).unwrap_err();
    let NotImported::Damaged { detail } = problem else {
        panic!("{problem:?}");
    };
    assert!(detail.contains("skill of player:"), "{detail}");
    assert_eq!(names(&empty), Vec::<PathBuf>::new());
}

/// Another save in that folder would be lost.
#[test]
fn a_save_is_not_exported_over_the_games_own() {
    let (home, saves, outside) = game_and_outside();
    for target in [
        home.path().join(ID),
        home.path().join("new.sqlite"),
        home.path()
            .join("../")
            .join(home.path().file_name().unwrap())
            .join("new.sqlite"),
    ] {
        assert_eq!(saves.export(ID, &target), Err(NotExported::OwnFolder));
    }
    assert_eq!(names(home.path()), [PathBuf::from(ID)]);
    let nowhere = outside.path().join("no folder/a.sqlite");
    assert_eq!(saves.export(ID, &nowhere), Err(NotExported::Refused));
    let file = outside.path().join("a.sqlite");
    assert_eq!(saves.export("no.sqlite", &file), Err(NotExported::Refused));
    assert!(!file.exists());
}

// spec: GAME-009
#[test]
fn a_file_that_is_not_a_save_stays_as_it_was() {
    let (home, saves, outside) = game_and_outside();
    let songs = outside.path().join("songs.sqlite");
    tamper(&songs, "CREATE TABLE songs (name TEXT)");
    let text = outside.path().join("notes.txt");
    fs::write(&text, "Buy more keyboards. ".repeat(100)).unwrap();
    let short = outside.path().join("short.sqlite");
    fs::write(&short, "SQLite format 3\0").unwrap();
    for file in [songs, text, short] {
        let before = fs::read(&file).unwrap();
        assert_eq!(saves.import(&file), Err(NotImported::NotASave), "{file:?}");
        assert_eq!(fs::read(&file).unwrap(), before);
    }
    assert_eq!(names(outside.path()).len(), 3);
    assert_eq!(names(home.path()), [PathBuf::from(ID)]);
    let missing = saves.import(&outside.path().join("a.sqlite"));
    assert_eq!(missing, Err(NotImported::Refused));
}

// spec: GAME-010
#[test]
fn a_save_of_another_version_says_if_it_is_newer() {
    for (change, problem) in [
        (
            "INSERT INTO __diesel_schema_migrations (version) VALUES ('9999')",
            NotImported::Newer,
        ),
        (
            "DELETE FROM __diesel_schema_migrations",
            NotImported::OtherVersion,
        ),
    ] {
        let (home, saves, outside) = game_and_outside();
        let file = outside.path().join("a.sqlite");
        saves.export(ID, &file).unwrap();
        tamper(&file, change);
        assert_eq!(saves.import(&file), Err(problem));
        assert_eq!(names(home.path()), [PathBuf::from(ID)]);
    }
}
