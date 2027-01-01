// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The system's own windows for choosing a file. Rust opens them, so the page
//! never learns or chooses where a file is.

use std::path::PathBuf;

/// What the user is choosing.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Ask<'a> {
    /// A file to read.
    Open {
        /// The title of the window.
        title: &'a str,
    },
    /// A place to write to. The system asks before it replaces a file.
    SaveAs {
        /// The title of the window.
        title: &'a str,
        /// The name that the file gets, unless the user changes it.
        name: &'a str,
    },
}

/// Shows a window and waits for it, so only an async command may use it. It
/// returns nothing if the user cancels.
pub(crate) struct FileWindow(pub(crate) Box<dyn Fn(Ask<'_>) -> Option<PathBuf> + Send + Sync>);

impl FileWindow {
    #[cfg(desktop)]
    pub(crate) fn of(app: &tauri::AppHandle) -> Self {
        use tauri::Manager;
        use tauri_plugin_dialog::DialogExt;

        let app = app.clone();
        Self(Box::new(move |ask| {
            let mut window = app.dialog().file();
            // So it can't go behind the game.
            if let Some(game) = app.get_webview_window("main") {
                window = window.set_parent(&game);
            }
            let chosen = match ask {
                Ask::Open { title } => window.set_title(title).blocking_pick_file(),
                Ask::SaveAs { title, name } => window
                    .set_title(title)
                    .set_file_name(name)
                    .blocking_save_file(),
            };
            chosen.and_then(|file| file.into_path().ok())
        }))
    }

    /// Phones have a share menu instead (docs/specs/new-game.md).
    #[cfg(mobile)]
    pub(crate) fn of(_: &tauri::AppHandle) -> Self {
        Self(Box::new(|_| None))
    }
}
