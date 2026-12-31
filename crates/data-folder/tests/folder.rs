// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! ADR 0009, on real folders.

use std::fs;

use data_folder::{DataFolder, FolderError};

#[test]
fn a_new_folder_is_created_and_left_empty() {
    let home = tempfile::tempdir().unwrap();
    let wanted = home.path().join("new/data");
    DataFolder::find(Some(wanted.clone())).unwrap();
    assert_eq!(fs::read_dir(wanted).unwrap().count(), 0);
}

#[test]
fn a_folder_that_is_already_there_keeps_its_files() {
    let home = tempfile::tempdir().unwrap();
    let save = home.path().join("save");
    fs::write(&save, "mine").unwrap();
    DataFolder::at(home.path()).unwrap();
    assert_eq!(fs::read_to_string(save).unwrap(), "mine");
}

/// The web view needs the whole path, wherever the game was started from.
#[test]
fn the_web_view_gets_a_whole_path_inside_the_folder() {
    let home = tempfile::tempdir().unwrap();
    let folder = DataFolder::at(home.path()).unwrap();
    assert_eq!(folder.web_view(), home.path().join("webview"));
    assert_eq!(folder.saves(), home.path().join("saves"));
    let relative = DataFolder::at("../../target/data-folder-test".as_ref()).unwrap();
    assert!(relative.web_view().is_absolute());
}

#[test]
fn a_file_in_the_way_is_an_error_that_says_what_to_do() {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join("data");
    fs::write(&file, "").unwrap();
    let error = DataFolder::find(Some(file.clone())).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!(
            "can't write to `{}`, choose another folder with --data-dir, ESM_DATA_DIR or esm.ron",
            file.display()
        )
    );
}

#[cfg(unix)]
#[test]
fn a_protected_folder_is_an_error() {
    use std::os::unix::fs::PermissionsExt;

    // An administrator can write anywhere.
    if is_administrator() {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    fs::set_permissions(home.path(), fs::Permissions::from_mode(0o555)).unwrap();
    let result = DataFolder::at(home.path());
    fs::set_permissions(home.path(), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(matches!(result, Err(FolderError::NotWritable { .. })));
}

#[cfg(unix)]
fn is_administrator() -> bool {
    use std::os::unix::fs::MetadataExt;

    fs::metadata("/proc/self").is_ok_and(|process| process.uid() == 0)
}

#[test]
fn the_base_world_is_next_to_the_program() {
    let world = data_folder::base_world().unwrap();
    let program = std::env::current_exe().unwrap();
    assert_eq!(world, program.parent().unwrap().join("worlds/base"));
}
