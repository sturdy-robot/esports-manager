// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the program is, as the user sees it.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(crate) fn folder(exe: &Path, get: impl Fn(&str) -> Option<OsString>) -> PathBuf {
    let seen = app_image(exe, get)
        .or_else(|| macos_app(exe))
        .unwrap_or_else(|| exe.to_owned());
    seen.parent().unwrap_or(&seen).to_owned()
}

/// The downloaded file, when the program runs from inside an `AppImage`.
fn app_image(exe: &Path, get: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    exe.starts_with(get("APPDIR")?)
        .then(|| get("APPIMAGE").map(PathBuf::from))?
}

fn macos_app(exe: &Path) -> Option<PathBuf> {
    exe.ancestors()
        .find(|folder| folder.extension().is_some_and(|end| end == "app"))
        .map(Path::to_owned)
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::path::Path;

    use super::folder;

    #[test]
    fn it_is_the_folder_of_the_program() {
        let found = folder(Path::new("/games/esm/esports-manager"), |_| None);
        assert_eq!(found, Path::new("/games/esm"));
    }

    /// An app on macOS is a folder that Finder shows as one file.
    #[test]
    fn a_macos_app_counts_as_one_file() {
        let exe = "/Games/eSports Manager.app/Contents/MacOS/esports-manager";
        assert_eq!(folder(Path::new(exe), |_| None), Path::new("/Games"));
    }

    /// An `AppImage` runs from a temporary folder that nobody can write to.
    fn app_image(name: &str) -> Option<OsString> {
        match name {
            "APPIMAGE" => Some("/games/esm/eSports_Manager.AppImage".into()),
            "APPDIR" => Some("/tmp/.mount_eSport".into()),
            _ => None,
        }
    }

    #[test]
    fn an_app_image_counts_as_one_file() {
        let exe = Path::new("/tmp/.mount_eSport/usr/bin/esports-manager");
        assert_eq!(folder(exe, app_image), Path::new("/games/esm"));
    }

    /// A terminal can be an `AppImage` too, and passes its variables on.
    #[test]
    fn the_app_image_of_another_program_is_ignored() {
        let exe = Path::new("/usr/games/esports-manager");
        assert_eq!(folder(exe, app_image), Path::new("/usr/games"));
    }
}
