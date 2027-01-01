// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The commands of Load game. The page names a save by its id, and only the
//! saves folder knows which file that is.

use app::{BrokenSave, NotRenamed, SavedGames};
use db::Saves;
use tauri::State;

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

#[cfg(test)]
mod tests {
    use std::fs;

    use app::{NotRenamed, SaveTitle, SavedGames};
    use db::Saves;
    use tauri::test::MockRuntime;
    use tauri::{App, Manager};

    use crate::commands::tests::{app_in, choices};
    use crate::commands::{get_career, start_career};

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
