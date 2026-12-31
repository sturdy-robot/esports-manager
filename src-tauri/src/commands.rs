// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Each command calls one use case. No game rules live here (ADR 0001).

use app::{About, BrokenSave, Career, NotSaved, Settings, SettingsAtStart, SettingsStore, Squad};
use data_folder::DataFolder;
use tauri::State;

use crate::preview::Preview;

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
pub(crate) fn get_career(preview: State<'_, Preview>) -> Result<Option<Career>, BrokenSave> {
    preview.ask(app::career)
}

/// The user's own team, or nothing outside a career.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_squad(preview: State<'_, Preview>) -> Result<Option<Squad>, BrokenSave> {
    preview.ask(app::squad)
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
    use app::ThemeChoice;
    use data_folder::DataFolder;
    use tauri::Manager;

    use crate::preview::Preview;

    #[test]
    fn the_career_commands_return_the_use_cases_answers() {
        let home = tempfile::tempdir().unwrap();
        let app = tauri::test::mock_app();
        app.manage(Preview::load(&DataFolder::at(home.path()).unwrap()).unwrap());
        let career = super::get_career(app.state()).unwrap();
        assert_eq!(career.unwrap().team.id, "team:jacare");
        let squad = super::get_squad(app.state()).unwrap();
        assert_eq!(squad.unwrap().starters.len(), 5);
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
