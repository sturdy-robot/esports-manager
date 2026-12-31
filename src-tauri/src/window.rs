// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The game's window.

use data_folder::DataFolder;
use tauri::{App, Runtime, WebviewWindowBuilder};

/// Opens the windows of `tauri.conf.json`. Tauri could do it alone, but then
/// the web view would keep its cache in a folder of the system (ADR 0009).
pub(crate) fn open<R: Runtime>(app: &App<R>, data: &DataFolder) -> tauri::Result<()> {
    for window in &app.config().app.windows {
        WebviewWindowBuilder::from_config(app, window)?
            .data_directory(data.web_view())
            // The web view of macOS can't use another folder, so it keeps nothing.
            .incognito(cfg!(target_os = "macos"))
            .build()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use data_folder::DataFolder;
    use tauri::Manager;
    use tauri::test::{mock_builder, mock_context, noop_assets};
    use tauri::utils::config::WindowConfig;

    #[test]
    fn the_window_opens_with_its_cache_in_the_data_folder() {
        let home = tempfile::tempdir().unwrap();
        let data = DataFolder::at(home.path()).unwrap();
        let mut context = mock_context(noop_assets());
        context.config_mut().app.windows = vec![WindowConfig {
            create: false,
            ..WindowConfig::default()
        }];
        let app = mock_builder().build(context).unwrap();
        super::open(&app, &data).unwrap();
        assert!(app.get_webview_window("main").is_some());
        assert!(data.web_view().is_dir());
    }
}
