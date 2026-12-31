// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Each command calls one use case. No game rules live here (ADR 0001).

use app::About;

#[tauri::command]
pub(crate) const fn get_about() -> About {
    app::about()
}

#[cfg(test)]
mod tests {
    #[test]
    fn get_about_returns_the_use_cases_answer() {
        assert_eq!(super::get_about(), app::about());
    }
}
