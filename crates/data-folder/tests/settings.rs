// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! docs/specs/settings.md, on real files.

use std::fs;

use app::{NotSaved, OvrLook, Settings, SettingsStore, ThemeChoice, settings_at_start};
use data_folder::DataFolder;
use disk::{chosen, folder, folder_with, names};

#[cfg(test)]
mod disk {
    use std::fs;
    use std::path::Path;

    use app::{OvrLook, Settings, ThemeChoice};
    use data_folder::DataFolder;
    use tempfile::TempDir;

    pub(crate) fn folder() -> (TempDir, DataFolder) {
        let home = tempfile::tempdir().unwrap();
        let data = DataFolder::at(home.path()).unwrap();
        (home, data)
    }

    pub(crate) fn folder_with(text: &str) -> (TempDir, DataFolder) {
        let (home, data) = folder();
        fs::write(home.path().join("settings.ron"), text).unwrap();
        (home, data)
    }

    pub(crate) fn chosen() -> Settings {
        Settings {
            language: Some("pt-BR".to_owned()),
            theme: ThemeChoice::Light,
            ovr_look: OvrLook::Tiles,
        }
    }

    pub(crate) fn names(folder: &Path) -> Vec<String> {
        let entries = fs::read_dir(folder).unwrap();
        let mut names: Vec<String> = entries
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }
}

#[test]
fn a_new_folder_has_the_defaults_and_no_complaint() {
    let (home, data) = folder();
    let start = settings_at_start(&data);
    assert_eq!(start.settings, Settings::default());
    assert_eq!(start.broken, None);
    assert_eq!(names(home.path()), [""; 0]);
}

/// spec: SETT-001
#[test]
fn settings_survive_a_restart() {
    let (home, data) = folder();
    data.save(chosen()).unwrap();
    let restarted = settings_at_start(&DataFolder::at(home.path()).unwrap());
    assert_eq!(restarted.settings, chosen());
    assert_eq!(restarted.broken, None);
}

#[test]
fn a_later_choice_replaces_the_earlier_one_and_leaves_no_other_file() {
    let (home, data) = folder();
    data.save(chosen()).unwrap();
    data.save(Settings::default()).unwrap();
    assert_eq!(settings_at_start(&data).settings, Settings::default());
    assert_eq!(names(home.path()), ["settings.ron"]);
}

/// People can read and change the file.
#[test]
fn the_file_is_plain_ron() {
    let (home, data) = folder();
    data.save(chosen()).unwrap();
    let text = fs::read_to_string(home.path().join("settings.ron")).unwrap();
    assert_eq!(
        text,
        "(\n    language: \"pt-BR\",\n    theme: light,\n    ovr_look: tiles,\n)\n"
    );
}

/// The folder can move to a computer in another language.
#[test]
fn a_language_that_nobody_chose_is_not_written() {
    let (home, data) = folder();
    data.save(Settings::default()).unwrap();
    let text = fs::read_to_string(home.path().join("settings.ron")).unwrap();
    assert!(!text.contains("language"), "{text}");
}

#[test]
fn a_missing_setting_has_its_default() {
    let (_home, data) = folder_with("(theme: dark)");
    let start = settings_at_start(&data);
    assert_eq!(start.settings.theme, ThemeChoice::Dark);
    assert_eq!(start.settings.ovr_look, OvrLook::Numbers);
    assert_eq!(start.broken, None);
}

#[test]
fn a_setting_of_a_newer_version_breaks_nothing() {
    let (_home, data) = folder_with("(theme: dark, text_size: 150)");
    let start = settings_at_start(&data);
    assert_eq!(start.settings.theme, ThemeChoice::Dark);
    assert_eq!(start.broken, None);
}

/// spec: SETT-005
#[test]
fn a_broken_file_is_kept_and_the_game_uses_the_defaults() {
    for text in ["(theme: ", "(theme: purple)", ""] {
        let (home, data) = folder_with(text);
        let start = settings_at_start(&data);
        assert_eq!(start.settings, Settings::default());
        assert_eq!(start.broken.unwrap().kept_as, "settings.broken.ron");
        let kept = fs::read_to_string(home.path().join("settings.broken.ron")).unwrap();
        assert_eq!(kept, text);
        assert_eq!(
            settings_at_start(&data).broken,
            None,
            "it says so only once"
        );
    }
}

/// spec: SETT-005
#[test]
fn a_file_that_isnt_text_is_kept_too() {
    let (home, data) = folder();
    let bytes = [0xff, 0x00, 0xfe];
    fs::write(home.path().join("settings.ron"), bytes).unwrap();
    let start = settings_at_start(&data);
    assert_eq!(start.settings, Settings::default());
    assert_eq!(start.broken.unwrap().kept_as, "settings.broken.ron");
    let kept = fs::read(home.path().join("settings.broken.ron")).unwrap();
    assert_eq!(kept, bytes);
}

#[test]
fn a_broken_file_that_cant_get_another_name_keeps_its_own() {
    let (home, data) = folder_with("(");
    fs::create_dir_all(home.path().join("settings.broken.ron/full")).unwrap();
    let start = settings_at_start(&data);
    assert_eq!(start.settings, Settings::default());
    assert_eq!(start.broken.unwrap().kept_as, "settings.ron");
}

#[test]
fn a_folder_that_went_away_is_reported() {
    let (home, data) = folder();
    drop(home);
    assert_eq!(data.save(chosen()), Err(NotSaved::Refused));
}
