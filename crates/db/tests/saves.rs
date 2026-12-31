// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A save keeps a world and gives it back.

#[cfg(test)]
mod small;

use std::fs;

use app::{GenreContent, Now, Save};
use db::{SaveError, SaveFile};
use diesel::dsl::{select, sql};
use diesel::sql_types::Text;
use diesel::{Connection, RunQueryDsl, SqliteConnection};
use helper::{new_save, now, tamper};
use small::world;

#[cfg(test)]
mod helper {
    use std::path::{Path, PathBuf};

    use app::Now;
    use db::SaveFile;
    use diesel::connection::SimpleConnection;
    use diesel::{Connection, SqliteConnection};
    use tempfile::TempDir;

    use crate::small::world;

    pub(crate) fn now() -> Now {
        Now {
            today: "2026-11-16".parse().unwrap(),
            team: "team:us".parse().unwrap(),
        }
    }

    pub(crate) fn new_save() -> (TempDir, PathBuf) {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("a save.sqlite");
        SaveFile::create(&file, &world(), &now()).unwrap();
        (home, file)
    }

    /// Changes a closed save the way another program would.
    pub(crate) fn tamper(file: &Path, sql: &str) {
        let mut connection = SqliteConnection::establish(file.to_str().unwrap()).unwrap();
        connection
            .batch_execute(&format!("PRAGMA foreign_keys = OFF; {sql}"))
            .unwrap();
    }
}

#[test]
fn a_save_gives_back_the_world_it_was_made_from() {
    let (_home, file) = new_save();
    let mut save = SaveFile::open(&file).unwrap();
    assert_eq!(save.now().unwrap(), now());
    let world = world();
    let GenreContent::Moba(content) = world.genre;
    for (id, team) in world.teams {
        let logo = world.logos.get(&id).cloned();
        assert_eq!(save.team(&id).unwrap(), (team, logo));
        let mut expected = content.clone();
        expected
            .players
            .retain(|_, player| player.team.as_ref() == Some(&id));
        assert!(!expected.players.is_empty());
        assert_eq!(save.players_of(&id).unwrap(), GenreContent::Moba(expected));
    }
}

#[test]
fn a_save_is_one_file() {
    let (home, file) = new_save();
    let save = SaveFile::open(&file).unwrap();
    let files = || fs::read_dir(home.path()).unwrap().count();
    assert_eq!(files(), 1);
    drop(save);
    assert_eq!(files(), 1);
}

// spec: GAME-007
#[test]
fn a_new_save_never_replaces_another() {
    let (home, file) = new_save();
    let before = fs::read(&file).unwrap();
    let again = SaveFile::create(&file, &world(), &now());
    assert!(matches!(again, Err(SaveError::NotCreated { .. })));
    assert_eq!(fs::read(&file).unwrap(), before);
    assert_eq!(fs::read_dir(home.path()).unwrap().count(), 1);
}

// spec: GAME-008
#[test]
fn a_save_that_fails_leaves_nothing_behind() {
    let home = tempfile::tempdir().unwrap();
    let nowhere = Now {
        team: "team:nobody".parse().unwrap(),
        ..now()
    };
    let save = SaveFile::create(&home.path().join("a.sqlite"), &world(), &nowhere);
    assert!(matches!(save, Err(SaveError::Refused(_))));
    assert_eq!(fs::read_dir(home.path()).unwrap().count(), 0);

    let nowhere = home.path().join("no folder/a.sqlite");
    let save = SaveFile::create(&nowhere, &world(), &now());
    assert!(matches!(save, Err(SaveError::NotCreated { .. })));
}

#[test]
fn a_file_that_is_not_there_is_not_made() {
    let home = tempfile::tempdir().unwrap();
    let save = SaveFile::open(&home.path().join("a.sqlite"));
    assert!(matches!(save, Err(SaveError::NotFound { .. })));
    assert_eq!(fs::read_dir(home.path()).unwrap().count(), 0);
}

// spec: GAME-009
#[test]
fn a_file_of_another_program_is_not_a_save() {
    let home = tempfile::tempdir().unwrap();
    let text = home.path().join("notes.txt");
    fs::write(&text, "Buy more keyboards. ".repeat(100)).unwrap();
    let other = home.path().join("other.sqlite");
    tamper(&other, "CREATE TABLE songs (name TEXT)");
    for file in [text, other] {
        let before = fs::read(&file).unwrap();
        let save = SaveFile::open(&file);
        assert!(matches!(save, Err(SaveError::NotASave { .. })), "{file:?}");
        assert_eq!(fs::read(&file).unwrap(), before);
    }
}

// spec: GAME-010
#[test]
fn a_save_of_another_version_does_not_open() {
    let newer = "INSERT INTO __diesel_schema_migrations (version) VALUES ('9999')";
    let older = "DELETE FROM __diesel_schema_migrations";
    for change in [newer, older] {
        let (_home, file) = new_save();
        tamper(&file, change);
        let save = SaveFile::open(&file);
        assert!(matches!(save, Err(SaveError::OtherVersion { .. })));
    }
}

/// What another program could write, and what the game says about it. A skill
/// of 0 must not become a 1, and so on.
const WRONG: &[(&str, &str)] = &[
    (
        "UPDATE career SET today = 'soon'",
        "`soon` can't be the day of the career",
    ),
    (
        "UPDATE career SET team = 'us'",
        "`us` can't be the team of the career",
    ),
    (
        "UPDATE teams SET name = ''",
        "`` can't be the name of team:us",
    ),
    (
        "UPDATE teams SET tag = 'us'",
        "`us` can't be the tag of team:us",
    ),
    (
        "UPDATE teams SET region = 'brazil'",
        "`brazil` can't be the region of team:us",
    ),
    (
        "UPDATE moba_roles SET name = ''",
        "`` can't be the name of role:",
    ),
    (
        "UPDATE moba_roles SET place = 256",
        "`256` can't be the place of role:",
    ),
    (
        "UPDATE moba_roles SET laning = -1",
        "`a number` can't be the weight of a skill of role:",
    ),
    (
        "UPDATE moba_players SET kiting = 0",
        "`a number` can't be the skill of player:",
    ),
    (
        "UPDATE moba_players SET role = 'mid'",
        "`mid` can't be the role of player:",
    ),
    (
        "UPDATE players SET nickname = ' '",
        "` ` can't be the name of player:",
    ),
    (
        "UPDATE players SET born = '2006-02-30'",
        "`2006-02-30` can't be the birth date of player:",
    ),
    (
        "UPDATE players SET country = 'Brazil'",
        "`Brazil` can't be the country of player:",
    ),
    (
        "UPDATE player_languages SET level = 'bad'",
        "`bad` can't be the language level of player:",
    ),
    (
        "UPDATE player_languages SET language = upper(language)",
        "can't be the language of player:",
    ),
];

// spec: GAME-011
#[test]
fn a_value_that_the_game_never_writes_is_named() {
    let team = "team:us";
    for (change, detail) in WRONG {
        let (_home, file) = new_save();
        tamper(&file, change);
        let mut save = SaveFile::open(&file).unwrap();
        let team = team.parse().unwrap();
        let problem = save
            .now()
            .map(drop)
            .and_then(|()| save.team(&team).map(drop))
            .and_then(|()| save.players_of(&team).map(drop));
        let problem = problem.unwrap_err();
        assert!(problem.detail.contains(detail), "{}", problem.detail);
    }
}

#[test]
fn a_team_that_is_not_in_the_save_is_an_error() {
    let (_home, file) = new_save();
    let mut save = SaveFile::open(&file).unwrap();
    let problem = save.team(&"team:nobody".parse().unwrap()).unwrap_err();
    assert_eq!(problem.detail, "can't use the save: Record not found");
}

/// These wait for the screens that will show them.
#[test]
fn a_save_keeps_what_no_screen_shows_yet() {
    let (_home, file) = new_save();
    let mut connection = SqliteConnection::establish(file.to_str().unwrap()).unwrap();
    for (query, kept) in [
        (
            "SELECT group_concat(id || ' ' || title || ' ' || version, ', ' ORDER BY place) FROM packages",
            "package:base A world 1.2.3, package:a_mod A world 1.2.3",
        ),
        (
            "SELECT id || ' ' || name FROM regions",
            "region:brazil Brazil",
        ),
        ("SELECT id FROM players WHERE team IS NULL", "player:d"),
    ] {
        let text: String = select(sql::<Text>(&format!("({query})")))
            .get_result(&mut connection)
            .unwrap();
        assert_eq!(text, kept);
    }
}
