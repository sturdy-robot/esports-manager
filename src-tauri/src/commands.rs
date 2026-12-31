// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Each command calls one use case. No game rules live here (ADR 0001).

use app::{About, Squad};
use tauri::State;

use crate::preview::Preview;

#[tauri::command]
pub(crate) const fn get_about() -> About {
    app::about()
}

/// The user's own team, or nothing outside a career.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_squad(preview: State<'_, Preview>) -> Option<Squad> {
    preview.squad()
}

#[cfg(test)]
mod tests {
    use tauri::Manager;

    use crate::preview::Preview;

    #[test]
    fn get_squad_returns_the_use_cases_answer() {
        let app = tauri::test::mock_app();
        app.manage(Preview::load().unwrap());
        let squad = super::get_squad(app.state());
        assert_eq!(squad.unwrap().team.id, "team:jacare");
    }

    #[test]
    fn get_about_returns_the_use_cases_answer() {
        assert_eq!(super::get_about(), app::about());
    }
}
