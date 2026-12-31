// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The pages outside the game, in the user's own browser.

use std::io;

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

/// Every page that the game can open. It can't open any other address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Page {
    /// The source code.
    Github,
}

impl Page {
    const fn address(self) -> &'static str {
        match self {
            Self::Github => "https://github.com/sturdy-robot/esports-manager",
        }
    }
}

/// No browser opened, so the user has to go to the address themselves.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub(crate) struct NoBrowser {
    address: &'static str,
}

/// How the system opens an address.
pub(crate) struct Browser(pub(crate) fn(&str) -> io::Result<()>);

#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn open_page(browser: State<'_, Browser>, page: Page) -> Result<(), NoBrowser> {
    let address = page.address();
    (browser.0)(address).map_err(|_| NoBrowser { address })
}

#[cfg(test)]
mod tests {
    use std::io;

    use tauri::Manager;

    use super::{Browser, NoBrowser, Page, open_page};

    const GITHUB: &str = "https://github.com/sturdy-robot/esports-manager";

    fn open_with(browser: fn(&str) -> io::Result<()>) -> Result<(), NoBrowser> {
        let app = tauri::test::mock_app();
        app.manage(Browser(browser));
        open_page(app.state(), Page::Github)
    }

    #[test]
    fn github_opens_at_the_games_own_page() {
        let opened = open_with(|address| {
            assert_eq!(address, GITHUB);
            Ok(())
        });
        assert_eq!(opened, Ok(()));
    }

    #[test]
    fn without_a_browser_the_user_gets_the_address() {
        let opened = open_with(|_| Err(io::Error::from(io::ErrorKind::NotFound)));
        assert_eq!(opened, Err(NoBrowser { address: GITHUB }));
    }
}
