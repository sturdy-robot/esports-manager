// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The desktop app: a window around the use cases in `app` (ADR 0001).

mod browser;
mod commands;
mod file_window;
#[cfg(target_os = "linux")]
mod linux_graphics;
mod matches;
mod new_game;
mod news;
#[cfg(desktop)]
mod options;
mod players;
mod saves;
mod window;

use data_folder::DataFolder;
use db::Saves;
use tauri::{App, Manager};

/// The commands React can call. The TypeScript bindings come from this list.
fn commands() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::new()
        // One TypeScript type for each Rust type.
        .disable_serde_phases()
        .commands(tauri_specta::collect_commands![
            browser::open_page,
            commands::can_quit,
            commands::cut_photo,
            commands::get_about,
            commands::get_career,
            commands::get_offer,
            commands::get_offered_pictures,
            commands::get_settings,
            commands::get_squad,
            commands::get_tournaments,
            commands::get_tournament,
            matches::get_next_match,
            matches::get_matches_today,
            matches::get_rival_pictures,
            matches::get_inbox,
            matches::answer_message,
            matches::go_on,
            matches::play_match,
            players::get_player,
            players::get_player_pictures,
            news::get_article,
            news::get_article_pictures,
            news::talk_about_article,
            news::stand_by_player,
            news::get_articles,
            commands::get_squad_pictures,
            commands::open_photo,
            commands::save_settings,
            commands::start_career,
            saves::can_move_saves,
            saves::delete_saves,
            saves::export_save,
            saves::get_saved_games,
            saves::import_save,
            saves::load_save,
            saves::rename_save
        ])
}

/// Opens the game window.
///
/// # Errors
///
/// Returns an error if the game can't write to its `data` folder, if the window
/// can't be created.
// `generate_context!` builds Tauri's own table of files with a `HashMap`. It
// holds no game state, so ADR 0005 doesn't apply.
#[allow(clippy::disallowed_types)]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> anyhow::Result<()> {
    #[cfg(target_os = "linux")]
    linux_graphics::prepare()?;
    let data = find_data_folder()?;
    let builder = tauri::Builder::default();
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_dialog::init());
    builder
        .manage(browser::Browser(|address| open::that_detached(address)))
        .invoke_handler(commands().invoke_handler())
        .setup(move |app| {
            // The page asks for the settings as soon as it opens.
            let data = data(app)?;
            app.manage(new_game::BaseWorld::find()?);
            app.manage(Saves::resume(data.saves(), new_game::stamp));
            app.manage(data);
            app.manage(file_window::FileWindow::of(app.handle()));
            window::open(app, &app.state::<DataFolder>())?;
            Ok(())
        })
        .run(tauri::generate_context!())?;
    Ok(())
}

/// Looks for the folder before the window opens, so a problem stops the start.
#[cfg(desktop)]
fn find_data_folder() -> anyhow::Result<impl FnOnce(&App) -> anyhow::Result<DataFolder>> {
    let options = <options::Options as clap::Parser>::parse();
    let folder = DataFolder::find(options.data_dir)?;
    Ok(|_: &App| Ok(folder))
}

/// The system chooses the folder, and only a running app can ask for it.
#[cfg(mobile)]
#[expect(
    clippy::disallowed_methods,
    reason = "ADR 0009: a phone gives the app one folder"
)]
fn find_data_folder() -> anyhow::Result<impl FnOnce(&App) -> anyhow::Result<DataFolder>> {
    Ok(|app: &App| Ok(DataFolder::at(&app.path().app_data_dir()?)?))
}

#[cfg(test)]
mod tests {
    use std::{env, fs, process};

    use specta_typescript::Typescript;

    // REUSE-IgnoreStart
    const HEADER: &str = "// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>\n//\n// SPDX-License-Identifier: GPL-3.0-or-later\n";
    // REUSE-IgnoreEnd

    /// `just bindings` sets `UPDATE_BINDINGS` to rewrite the file.
    #[test]
    fn typescript_bindings_are_up_to_date() {
        let committed = concat!(env!("CARGO_MANIFEST_DIR"), "/../src/bindings.ts");
        let fresh = env::temp_dir().join(format!("esm-bindings-{}.ts", process::id()));
        super::commands()
            .export(Typescript::default().header(HEADER), &fresh)
            .unwrap();
        let generated = fs::read_to_string(&fresh).unwrap();
        fs::remove_file(&fresh).unwrap();
        if env::var_os("UPDATE_BINDINGS").is_some() {
            fs::write(committed, &generated).unwrap();
        }
        assert!(
            fs::read_to_string(committed).unwrap_or_default() == generated,
            "src/bindings.ts is out of date, run `just bindings`"
        );
    }
}
