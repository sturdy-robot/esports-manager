// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The desktop app: a window around the use cases in `app` (ADR 0001).

mod commands;
#[cfg(target_os = "linux")]
mod linux_graphics;
mod preview;

/// The commands React can call. The TypeScript bindings come from this list.
fn commands() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::new()
        // One TypeScript type for each Rust type.
        .disable_serde_phases()
        .commands(tauri_specta::collect_commands![
            commands::get_about,
            commands::get_career,
            commands::get_squad
        ])
}

/// Opens the game window.
///
/// # Errors
///
/// Returns an error if the window can't be created, or if a development build
/// can't read the sample world.
// `generate_context!` builds Tauri's own table of files with a `HashMap`. It
// holds no game state, so ADR 0005 doesn't apply.
#[allow(clippy::disallowed_types)]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> tauri::Result<()> {
    #[cfg(target_os = "linux")]
    linux_graphics::prepare()?;
    tauri::Builder::default()
        .manage(preview::Preview::load()?)
        .invoke_handler(commands().invoke_handler())
        .run(tauri::generate_context!())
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
