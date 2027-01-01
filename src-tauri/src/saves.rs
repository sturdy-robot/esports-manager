// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The commands of Load game. The page names a save by its id, and only the
//! saves folder knows which file that is.

use std::path::Path;

use app::{BrokenSave, Imported, NotExported, NotImported, NotRenamed, SavedGames};
use db::Saves;
use serde::Serialize;
use specta::Type;
use tauri::State;

use crate::file_window::{Ask, FileWindow};
use crate::new_game::BaseWorld;

/// Every career and its saves.
// Each save is a file to open, and `async` keeps the window alive.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_saved_games(
    world: State<'_, BaseWorld>,
    saves: State<'_, Saves>,
) -> Result<SavedGames, BrokenSave> {
    Ok(app::saved_games(saves.list()?, &world.installed()))
}

/// Makes a save the career in progress.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its arguments by value"
)]
pub(crate) fn load_save(saves: State<'_, Saves>, id: String) -> Result<(), BrokenSave> {
    saves.load(&id)
}

/// Gives a save the user's own name.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its arguments by value"
)]
pub(crate) fn rename_save(
    saves: State<'_, Saves>,
    id: String,
    name: String,
) -> Result<(), NotRenamed> {
    Ok(saves.rename(&id, &app::save_name(&name)?)?)
}

/// Deletes these saves for good. The page has asked the user first.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its arguments by value"
)]
pub(crate) fn delete_saves(saves: State<'_, Saves>, ids: Vec<String>) -> Result<(), BrokenSave> {
    saves.delete(&ids)
}

/// Whether the user can choose files. A phone has a share menu instead, which
/// comes with the game for phones.
#[tauri::command]
pub(crate) const fn can_move_saves() -> bool {
    cfg!(desktop)
}

/// Copies a save to a place that the user chooses. It returns the name of the
/// new file, or nothing if the user cancels.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its arguments by value"
)]
pub(crate) fn export_save(
    window: State<'_, FileWindow>,
    saves: State<'_, Saves>,
    id: String,
    title: String,
    name: String,
) -> Result<Option<String>, NotExported> {
    let name = app::save_file_name(&name);
    let ask = Ask::SaveAs {
        title: &title,
        name: &name,
    };
    let Some(file) = (window.0)(ask) else {
        return Ok(None);
    };
    saves.export(&id, &file)?;
    Ok(Some(name_of(&file)))
}

/// What happened to the file that the user chose.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub(crate) struct ImportAnswer {
    /// The name of the file.
    file: String,
    /// The save, or why there is none.
    result: ImportResult,
}

/// See [`ImportAnswer`].
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ImportResult {
    /// The save is in the list.
    Done(Imported),
    /// The game can't use the file.
    Failed(NotImported),
}

/// Copies a save from a file that the user chooses, or returns nothing if they
/// cancel.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its arguments by value"
)]
pub(crate) fn import_save(
    window: State<'_, FileWindow>,
    saves: State<'_, Saves>,
    title: String,
) -> Option<ImportAnswer> {
    let file = (window.0)(Ask::Open { title: &title })?;
    let result = match saves.import(&file) {
        Ok(imported) => ImportResult::Done(imported),
        Err(reason) => ImportResult::Failed(reason),
    };
    Some(ImportAnswer {
        file: name_of(&file),
        result,
    })
}

fn name_of(file: &Path) -> String {
    let name = file.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use app::{NotImported, NotRenamed, SaveTitle, SavedGames};
    use db::Saves;
    use tauri::test::MockRuntime;
    use tauri::{App, Manager};

    use crate::commands::tests::{app_in, choices};
    use crate::commands::{get_career, start_career};
    use crate::file_window::{Ask, FileWindow};
    use crate::saves::{ImportAnswer, ImportResult};

    /// The user chooses this file, and the window suggested this name.
    fn choose(app: &App<MockRuntime>, file: Option<PathBuf>, suggested: &'static str) {
        app.manage(FileWindow(Box::new(move |ask| {
            if let Ask::SaveAs { name, .. } = ask {
                assert_eq!(name, suggested);
            }
            file.clone()
        })));
    }

    // spec: GAME-024
    #[test]
    fn a_save_goes_through_a_file_to_another_device() {
        let [home, other, outside] = [0, 1, 2].map(|_| tempfile::tempdir().unwrap());
        let app = app_in(home.path(), "../content/base");
        start_career(app.state(), app.state(), choices("team:furada")).unwrap();
        let games = saved(&app);
        let id = games
            .careers
            .first()
            .unwrap()
            .saves
            .first()
            .unwrap()
            .id
            .clone();
        let file = outside.path().join("Rafa.sqlite");
        choose(&app, Some(file.clone()), "Rafa Moraes, FURADA.sqlite");
        let (title, name) = ("Export".to_owned(), "Rafa Moraes, FURADA".to_owned());
        let exported = super::export_save(app.state(), app.state(), id.clone(), title, name);
        assert_eq!(exported, Ok(Some("Rafa.sqlite".to_owned())));

        let there = app_in(other.path(), "../content/base");
        choose(&there, Some(file), "");
        let import = || super::import_save(there.state(), there.state(), "Import".to_owned());
        for is_new in [true, false] {
            let answer = import().unwrap();
            assert_eq!(answer.file, "Rafa.sqlite");
            let ImportResult::Done(imported) = answer.result else {
                panic!("{answer:?}");
            };
            assert_eq!(
                (imported.save.as_str(), imported.is_new),
                (id.as_str(), is_new)
            );
            assert_eq!(imported.career, games.careers.first().unwrap().id);
        }
        assert!(get_career(there.state()).unwrap().is_some());
    }

    #[test]
    fn a_window_that_closes_without_a_file_does_nothing() {
        let home = tempfile::tempdir().unwrap();
        let app = app_in(home.path(), "../content/base");
        choose(&app, None, "a.sqlite");
        let export = super::export_save(
            app.state(),
            app.state(),
            "no.sqlite".to_owned(),
            String::new(),
            "a".to_owned(),
        );
        assert_eq!(export, Ok(None));
        assert_eq!(
            super::import_save(app.state(), app.state(), String::new()),
            None
        );
    }

    #[test]
    fn a_file_that_is_not_a_save_says_so() {
        let home = tempfile::tempdir().unwrap();
        let app = app_in(home.path(), "../content/base");
        choose(&app, Some("Cargo.toml".into()), "");
        let answer = super::import_save(app.state(), app.state(), String::new());
        let expected = ImportAnswer {
            file: "Cargo.toml".to_owned(),
            result: ImportResult::Failed(NotImported::NotASave),
        };
        assert_eq!(answer, Some(expected));
    }

    #[test]
    fn a_computer_can_move_saves() {
        assert!(super::can_move_saves());
    }

    fn saved(app: &App<MockRuntime>) -> SavedGames {
        super::get_saved_games(app.state(), app.state()).unwrap()
    }

    #[test]
    fn a_career_can_be_found_loaded_named_and_deleted() {
        let home = tempfile::tempdir().unwrap();
        let app = app_in(home.path(), "../content/base");
        for team in ["team:furada", "team:lowd"] {
            start_career(app.state(), app.state(), choices(team)).unwrap();
        }
        let games = saved(&app);
        let teams: Vec<_> = games
            .careers
            .iter()
            .map(|one| one.team.id.as_str())
            .collect();
        assert_eq!(teams, ["team:lowd", "team:furada"]);
        assert!(
            games
                .careers
                .iter()
                .all(|one| one.world.iter().all(|part| part.is_installed))
        );

        let old = games.careers.last().unwrap().saves.first().unwrap();
        assert_eq!(old.title, SaveTitle::FirstDay);
        super::load_save(app.state(), old.id.clone()).unwrap();
        let career = get_career(app.state()).unwrap().unwrap();
        assert_eq!(career.team.id, "team:furada");

        let rename = |name: &str| super::rename_save(app.state(), old.id.clone(), name.to_owned());
        assert_eq!(rename(" "), Err(NotRenamed::BadName));
        assert_eq!(rename("Derby"), Ok(()));
        let games = saved(&app);
        let named = games.careers.last().unwrap().saves.first().unwrap();
        assert_eq!(named.title, SaveTitle::Own("Derby".to_owned()));

        super::delete_saves(app.state(), vec![old.id.clone()]).unwrap();
        assert_eq!(saved(&app).careers.len(), 1);
        assert_eq!(fs::read_dir(home.path()).unwrap().count(), 1);
    }

    /// spec: GAME-005
    #[test]
    fn without_its_world_a_career_still_opens() {
        let home = tempfile::tempdir().unwrap();
        let app = app_in(home.path(), "../content/base");
        start_career(app.state(), app.state(), choices("team:furada")).unwrap();
        drop(app);
        let app = app_in(home.path(), "nowhere");
        let games = saved(&app);
        let career = games.careers.first().unwrap();
        assert!(career.world.iter().all(|part| !part.is_installed));
        let id = career.saves.first().unwrap().id.clone();
        assert_eq!(super::load_save(app.state::<Saves>(), id), Ok(()));
    }
}
