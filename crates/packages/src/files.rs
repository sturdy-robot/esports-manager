// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Finds the files of a package. Nothing here knows what is inside them.

use std::fs::{self, DirEntry};
use std::io;
use std::path::{Path, PathBuf};

use app::{Problem, Reason};

/// A `.ron` file that nobody has read yet.
#[derive(Debug)]
pub(crate) struct FoundFile {
    path: PathBuf,
    /// The file's name without `.ron`.
    pub(crate) name: String,
}

impl FoundFile {
    pub(crate) fn read(&self, problems: &mut Vec<Problem>) -> Option<SourceFile> {
        let Ok(text) = fs::read_to_string(&self.path) else {
            problems.push(self.problem(Reason::Unreadable));
            return None;
        };
        // Some Windows editors start a file with this invisible mark.
        let text = match text.strip_prefix('\u{feff}') {
            Some(rest) => rest.to_owned(),
            None => text,
        };
        let path = self.path.display().to_string();
        Some(SourceFile { path, text })
    }

    pub(crate) fn problem(&self, reason: Reason) -> Problem {
        whole_file(&self.path, reason)
    }
}

/// The text of a file that problems can point at.
#[derive(Debug)]
pub(crate) struct SourceFile {
    /// As the user would type it.
    pub(crate) path: String,
    pub(crate) text: String,
}

/// Every folder a package can have. Each file in one is one thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Folder {
    Teams,
    Roles,
    Players,
}

impl Folder {
    const ALL: [Self; 3] = [Self::Teams, Self::Roles, Self::Players];

    const fn name(self) -> &'static str {
        match self {
            Self::Teams => "teams",
            Self::Roles => "roles",
            Self::Players => "players",
        }
    }

    fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|folder| folder.name() == name)
    }
}

const MANIFEST: &str = "manifest.ron";

#[derive(Debug, Default)]
pub(crate) struct PackageFiles {
    pub(crate) manifest: Option<FoundFile>,
    pub(crate) things: Vec<(Folder, FoundFile)>,
}

/// Finds every file of the package in `root`, always in the same order.
pub(crate) fn find(root: &Path, problems: &mut Vec<Problem>) -> PackageFiles {
    let mut files = PackageFiles::default();
    for entry in entries(root, problems) {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(folder) = Folder::named(&name).filter(|_| path.is_dir()) {
            let inside = entries(&path, problems);
            let things = inside
                .iter()
                .filter_map(|entry| find_thing(entry.path(), problems))
                .map(|file| (folder, file));
            files.things.extend(things);
        } else if name == MANIFEST {
            files.manifest = find_thing(path, problems);
        } else if !is_ignored(&name) {
            problems.push(whole_file(&path, unknown_file()));
        }
    }
    files
}

pub(crate) fn whole_file(path: &Path, reason: Reason) -> Problem {
    Problem {
        file: path.display().to_string(),
        place: None,
        field: None,
        reason,
    }
}

fn unknown_file() -> Reason {
    let known = [MANIFEST].into_iter().chain(Folder::ALL.map(Folder::name));
    Reason::UnknownFile {
        known: known.map(str::to_owned).collect(),
    }
}

/// Files for people and tools, which the game doesn't read.
fn is_ignored(name: &str) -> bool {
    name == "README.md" || name.starts_with("LICENSE") || name.starts_with('.')
}

fn entries(folder: &Path, problems: &mut Vec<Problem>) -> Vec<DirEntry> {
    let listed: io::Result<Vec<DirEntry>> = fs::read_dir(folder).and_then(Iterator::collect);
    let Ok(mut entries) = listed else {
        problems.push(whole_file(folder, Reason::Unreadable));
        return Vec::new();
    };
    entries.sort_by_key(DirEntry::file_name);
    entries
}

fn find_thing(path: PathBuf, problems: &mut Vec<Problem>) -> Option<FoundFile> {
    let file_name = path.file_name()?.to_string_lossy();
    if let Some(name) = file_name.strip_suffix(".ron") {
        let name = name.to_owned();
        return Some(FoundFile { path, name });
    }
    if !is_ignored(&file_name) {
        problems.push(whole_file(&path, Reason::NotRon));
    }
    None
}
