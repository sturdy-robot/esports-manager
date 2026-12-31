// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reads the files of a package. Nothing here knows what they mean.

use std::fs::{self, DirEntry};
use std::io;
use std::path::{Path, PathBuf};

use app::{Problem, Reason};

use crate::picture::{self, Picture, Pictures};

/// The text of a file that problems can point at.
#[derive(Debug)]
pub(crate) struct SourceFile {
    /// As the user would type it.
    pub(crate) path: String,
    pub(crate) text: String,
}

const MANIFEST: &str = "manifest.ron";

#[derive(Debug)]
pub(crate) struct PackageFiles {
    pub(crate) manifest: Option<SourceFile>,
    /// Every other `.ron` file, always in the same order.
    pub(crate) others: Vec<SourceFile>,
    pub(crate) pictures: Pictures,
}

/// Reads every file of the package in `root`, and lists those it can't read.
pub(crate) fn read(root: &Path) -> (PackageFiles, Vec<Problem>) {
    let mut problems = Vec::new();
    let mut paths = Vec::new();
    find(root, &mut paths, &mut problems);
    let (pictures, paths): (Vec<PathBuf>, Vec<PathBuf>) =
        paths.into_iter().partition(|path| is_picture(path));
    let pictures = pictures
        .iter()
        .map(|path| (path_inside(root, path), read_picture(path, &mut problems)))
        .collect();
    let is_manifest = |path: &PathBuf| *path == root.join(MANIFEST);
    let (manifests, others): (Vec<PathBuf>, Vec<PathBuf>) =
        paths.into_iter().partition(is_manifest);
    // A folder that can't be read is already a problem.
    if manifests.is_empty() && root.is_dir() {
        problems.push(whole_file(root, Reason::NoManifest));
    }
    let mut read_all = |paths: Vec<PathBuf>| -> Vec<SourceFile> {
        let read = |path: PathBuf| read_file(&path, &mut problems);
        paths.into_iter().filter_map(read).collect()
    };
    let files = PackageFiles {
        manifest: read_all(manifests).pop(),
        others: read_all(others),
        pictures,
    };
    (files, problems)
}

fn find(folder: &Path, paths: &mut Vec<PathBuf>, problems: &mut Vec<Problem>) {
    let listed: io::Result<Vec<DirEntry>> = fs::read_dir(folder).and_then(Iterator::collect);
    let Ok(mut entries) = listed else {
        problems.push(whole_file(folder, Reason::Unreadable));
        return;
    };
    entries.sort_by_key(DirEntry::file_name);
    for entry in entries {
        let path = entry.path();
        if is_for_people(&entry.file_name().to_string_lossy()) {
            continue;
        }
        // A link to a folder isn't followed, because it could lead back here.
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            find(&path, paths, problems);
        } else if has_extension(&path, "ron") || is_picture(&path) {
            paths.push(path);
        } else {
            problems.push(whole_file(&path, Reason::NotRon));
        }
    }
}

fn has_extension(path: &Path, wanted: &str) -> bool {
    path.extension()
        .is_some_and(|extension| extension == wanted)
}

fn is_picture(path: &Path) -> bool {
    has_extension(path, "svg") || has_pixels(path)
}

fn has_pixels(path: &Path) -> bool {
    picture::PIXELS
        .iter()
        .any(|extension| has_extension(path, extension))
}

/// The path from the package's folder, written the same way on every system.
fn path_inside(root: &Path, path: &Path) -> String {
    let inside = path.strip_prefix(root).unwrap_or(path);
    let parts: Vec<_> = inside.iter().map(|part| part.to_string_lossy()).collect();
    parts.join("/")
}

fn read_picture(path: &Path, problems: &mut Vec<Problem>) -> Option<Picture> {
    let size = fs::metadata(path).map_or(0, |file| file.len());
    let picture = picture::check_size(size).and_then(|()| {
        if has_pixels(path) {
            let bytes = fs::read(path).map_err(|_| Reason::Unreadable)?;
            picture::read_pixels(bytes)
        } else {
            picture::read_shapes(read_text(path)?)
        }
    });
    picture
        .map_err(|reason| problems.push(whole_file(path, reason)))
        .ok()
}

/// Files and folders for people and tools, which the game doesn't read.
fn is_for_people(name: &str) -> bool {
    name == "README.md" || name.starts_with("LICENSE") || name.starts_with('.')
}

fn read_file(path: &Path, problems: &mut Vec<Problem>) -> Option<SourceFile> {
    let text = read_text(path)
        .map_err(|reason| problems.push(whole_file(path, reason)))
        .ok()?;
    let path = path.display().to_string();
    Some(SourceFile { path, text })
}

fn read_text(path: &Path) -> Result<String, Reason> {
    let text = fs::read_to_string(path).map_err(|_| Reason::Unreadable)?;
    // Some Windows editors start a file with this invisible mark.
    Ok(match text.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_owned(),
        None => text,
    })
}

fn whole_file(path: &Path, reason: Reason) -> Problem {
    Problem {
        file: path.display().to_string(),
        place: None,
        field: None,
        reason,
    }
}
