// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Each command calls one use case. No game rules live here (ADR 0001).

use app::{
    About, BrokenSave, Career, Choices, NoWorld, NotSaved, NotStarted, Offer, Pictures, Settings,
    SettingsAtStart, SettingsStore, Squad,
};
use data_folder::DataFolder;
use db::Saves;
use tauri::State;

use crate::new_game::BaseWorld;

#[tauri::command]
pub(crate) const fn get_about() -> About {
    app::about()
}

/// Whether the game can close itself. On a phone, the system does that.
#[tauri::command]
pub(crate) const fn can_quit() -> bool {
    cfg!(desktop)
}

/// The career in progress, or nothing outside one.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_career(saves: State<'_, Saves>) -> Result<Option<Career>, BrokenSave> {
    saves.ask(app::career)
}

/// The user's own team, or nothing outside a career.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_squad(saves: State<'_, Saves>) -> Result<Option<Squad>, BrokenSave> {
    saves.ask(app::squad)
}

/// The pictures of the user's own players, or nothing outside a career.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_squad_pictures(saves: State<'_, Saves>) -> Result<Option<Pictures>, BrokenSave> {
    saves.ask(app::squad_pictures)
}

/// The pictures of a team that New Game shows. They come one team at a time,
/// because a world can have hundreds.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its arguments by value"
)]
pub(crate) fn get_offered_pictures(
    world: State<'_, BaseWorld>,
    team: String,
) -> Result<Pictures, NoWorld> {
    Ok(app::offered_pictures(&world.load()?, &team))
}

/// Everything that New Game shows.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_offer(world: State<'_, BaseWorld>) -> Result<Offer, NoWorld> {
    Ok(app::offer(&world.load()?))
}

/// Starts a career and makes it the one in progress.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn start_career(
    world: State<'_, BaseWorld>,
    saves: State<'_, Saves>,
    choices: Choices,
) -> Result<(), NotStarted> {
    app::start(&world.load()?, &choices, saves.inner())
}

/// The user's settings, and whether their file was broken.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_settings(data: State<'_, DataFolder>) -> SettingsAtStart {
    app::settings_at_start(data.inner())
}

/// Keeps the user's settings.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn save_settings(
    data: State<'_, DataFolder>,
    settings: Settings,
) -> Result<(), NotSaved> {
    data.save(settings)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use app::{Choices, NotStarted, Start, ThemeChoice};
    use data_folder::DataFolder;
    use db::Saves;
    use tauri::Manager;
    use tempfile::TempDir;

    use crate::new_game::{BaseWorld, stamp};

    fn choices(team: &str) -> Choices {
        Choices {
            team: team.to_owned(),
            start: Start::Roster,
            background: "background:analyst".to_owned(),
            picture: "picture:silhouette_1".to_owned(),
            pronouns: app::Pronouns::She,
            country: "BR".to_owned(),
            name: "Rafa Moraes".to_owned(),
        }
    }

    /// spec: GAME-006
    #[test]
    fn a_career_goes_on_after_a_restart() {
        let home = tempfile::tempdir().unwrap();
        let app = tauri::test::mock_app();
        app.manage(BaseWorld::at("../content/base"));
        app.manage(Saves::resume(home.path().to_owned(), stamp));
        assert_eq!(super::get_career(app.state()), Ok(None));
        assert_eq!(super::get_squad(app.state()), Ok(None));
        assert_eq!(super::get_squad_pictures(app.state()), Ok(None));

        let offer = super::get_offer(app.state()).unwrap();
        let team = &offer.regions.first().unwrap().teams.first().unwrap().team;
        super::start_career(app.state(), app.state(), choices(&team.id)).unwrap();

        let restarted = tauri::test::mock_app();
        restarted.manage(Saves::resume(home.path().to_owned(), stamp));
        for app in [app, restarted] {
            let career = super::get_career(app.state()).unwrap().unwrap();
            assert_eq!(career.team.id, team.id);
            assert_eq!(career.today, offer.roster_start);
            let squad = super::get_squad(app.state()).unwrap().unwrap();
            assert_eq!(squad.starters.len(), 5);
        }
    }

    /// Copies the base world, and gives one player of FURADA a picture.
    fn world_with_a_picture() -> TempDir {
        let world = tempfile::tempdir().unwrap();
        let base = Path::new("../content/base");
        fs::create_dir(world.path().join("teams")).unwrap();
        for folder in ["", "teams"] {
            let files = fs::read_dir(base.join(folder)).unwrap();
            let paths = files.map(|file| file.unwrap().path());
            for from in paths.filter(|path| path.is_file()) {
                let name = from.file_name().unwrap();
                fs::copy(&from, world.path().join(folder).join(name)).unwrap();
            }
        }
        let furada = world.path().join("teams/furada.ron");
        let text = fs::read_to_string(&furada).unwrap();
        let picture = "picture: \"teams/furada.svg\", nickname:";
        fs::write(furada, text.replacen("nickname:", picture, 1)).unwrap();
        world
    }

    /// spec: PLYR-013
    #[test]
    fn a_player_keeps_their_picture_in_a_career() {
        let home = tempfile::tempdir().unwrap();
        let world = world_with_a_picture();
        let app = tauri::test::mock_app();
        app.manage(BaseWorld::at(world.path().to_str().unwrap()));
        app.manage(Saves::resume(home.path().to_owned(), stamp));
        let offered = super::get_offered_pictures(app.state(), "team:furada".to_owned()).unwrap();
        assert_eq!(offered.len(), 1);
        super::start_career(app.state(), app.state(), choices("team:furada")).unwrap();
        let kept = super::get_squad_pictures(app.state()).unwrap();
        assert_eq!(kept, Some(offered));
    }

    /// Without its file, a picture would show as a silhouette.
    #[test]
    fn every_drawn_picture_on_offer_has_its_file() {
        let app = tauri::test::mock_app();
        app.manage(BaseWorld::at("../content/base"));
        let offer = super::get_offer(app.state()).unwrap();
        let mut drawn: Vec<String> = offer
            .pictures
            .iter()
            .filter_map(|id| id.strip_prefix("picture:coach_"))
            .map(|number| format!("coach_{number}.webp"))
            .collect();
        drawn.sort();
        let mut files: Vec<String> = fs::read_dir("../src/assets/coaches")
            .unwrap()
            .map(|file| file.unwrap().file_name().into_string().unwrap())
            .collect();
        files.sort();
        assert_eq!(drawn, files);
    }

    #[test]
    fn a_missing_world_only_stops_new_game() {
        let home = tempfile::tempdir().unwrap();
        let app = tauri::test::mock_app();
        app.manage(BaseWorld::at("nowhere"));
        app.manage(Saves::resume(home.path().to_owned(), stamp));
        assert!(super::get_offer(app.state()).is_err());
        let result = super::start_career(app.state(), app.state(), choices("team:furada"));
        assert_eq!(result, Err(NotStarted::NoWorld));
        assert_eq!(super::get_career(app.state()), Ok(None));
    }

    #[test]
    fn the_settings_commands_use_the_data_folder() {
        let home = tempfile::tempdir().unwrap();
        let app = tauri::test::mock_app();
        app.manage(DataFolder::at(home.path()).unwrap());
        let mut settings = super::get_settings(app.state()).settings;
        assert_eq!(settings.theme, ThemeChoice::System);
        settings.theme = ThemeChoice::Dark;
        super::save_settings(app.state(), settings).unwrap();
        let settings = super::get_settings(app.state()).settings;
        assert_eq!(settings.theme, ThemeChoice::Dark);
    }

    #[test]
    fn a_computer_can_quit_the_game() {
        assert!(super::can_quit());
    }

    #[test]
    fn get_about_returns_the_use_cases_answer() {
        assert_eq!(super::get_about(), app::about());
    }
}
