// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Puts packages on top of each other and checks the result.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use app::{GenreContent, PackageId, PackageInfo, Place, Problem, Reason, World, WorldSource};
use domain::{Id, Kind, PlayerId, Team, TeamId};
use moba::{Player, Role, RoleId};
use serde::de::DeserializeOwned;

use crate::checked::Checked;
use crate::convert;
use crate::files::{self, Folder, FoundFile, SourceFile, whole_file};
use crate::parse::parse;
use crate::raw;

/// The only version of the format so far.
const FORMAT: u32 = 1;

/// The folders of a world's packages, in order. A later one replaces things of
/// an earlier one.
#[derive(Debug)]
pub struct Folders(pub Vec<PathBuf>);

impl WorldSource for Folders {
    fn load(&self) -> Result<World, Vec<Problem>> {
        let mut draft = Draft::default();
        for folder in &self.0 {
            draft.add(folder);
        }
        draft.finish()
    }
}

/// A thing, and the file that a problem with it must point at.
struct Entry<T> {
    value: T,
    file: SourceFile,
}

type Entries<K, T> = BTreeMap<Id<K>, Entry<T>>;

/// A world that may still have problems.
#[derive(Default)]
struct Draft {
    problems: Vec<Problem>,
    /// Every id with a file, even a broken one. Its own problem is enough, so
    /// whatever points at it isn't reported too.
    ids: BTreeSet<String>,
    package_ids: BTreeSet<PackageId>,
    has_unknown_format: bool,
    packages: Vec<PackageInfo>,
    teams: BTreeMap<TeamId, Entry<Team>>,
    roles: BTreeMap<RoleId, Entry<Role>>,
    players: BTreeMap<PlayerId, Entry<Player>>,
}

impl Draft {
    fn add(&mut self, folder: &Path) {
        let found = files::find(folder, &mut self.problems);
        match &found.manifest {
            Some(manifest) if !self.add_manifest(manifest) => {
                self.has_unknown_format = true;
                return;
            }
            // A folder that can't be read is already a problem.
            None if folder.is_dir() => {
                self.problems.push(whole_file(folder, Reason::NoManifest));
            }
            Some(_) | None => {}
        }
        for (folder, file) in found.things {
            self.add_thing(folder, &file);
        }
    }

    /// Returns whether the game knows how to read the rest of the package.
    fn add_manifest(&mut self, found: &FoundFile) -> bool {
        let Some(file) = &found.read(&mut self.problems) else {
            return true;
        };
        let is_known = self.check_manifest(file);
        // Even a broken package is there for those that need it.
        if let Some(raw::ManifestId { id: Checked(id) }) = parse(file, &mut Vec::new()) {
            self.package_ids.insert(id);
        }
        is_known
    }

    fn check_manifest(&mut self, file: &SourceFile) -> bool {
        // Only the format first: the rest of another one may look like nonsense.
        let Some(raw::ManifestFormat { format }) = parse(file, &mut self.problems) else {
            return true;
        };
        if format != FORMAT {
            let reason = Reason::UnknownFormat(format);
            self.problems.push(in_file(file, reason));
            return false;
        }
        let Some(manifest) = parse(file, &mut self.problems) else {
            return true;
        };
        let (id, needs, info) = convert::manifest(manifest);
        for needed in needs {
            if !self.package_ids.contains(&needed) {
                let found = mentions(file, "needs", &needed.to_string(), Reason::MissingPackage);
                self.problems.extend(found);
            }
        }
        if self.package_ids.contains(&id) {
            let reason = Reason::RepeatedPackage(id.to_string());
            self.problems.push(in_file(file, reason));
        }
        self.packages.push(info);
        true
    }

    fn add_thing(&mut self, folder: Folder, file: &FoundFile) {
        let Self { problems, ids, .. } = self;
        let mut reader = Reader { problems, ids };
        match folder {
            Folder::Teams => reader.add(file, &mut self.teams, |team| Ok(convert::team(team))),
            Folder::Roles => reader.add(file, &mut self.roles, convert::role),
            Folder::Players => {
                reader.add(file, &mut self.players, |player| {
                    Ok(convert::player(player))
                });
            }
        }
    }

    fn check_references(&mut self) {
        // What they point at may be in the package that nobody could read.
        if self.has_unknown_format {
            return;
        }
        for Entry { value, file } in self.players.values() {
            let team = value.team.as_ref().map(|team| ("team", team.to_string()));
            let missing = team
                .into_iter()
                .chain([("role", value.role.to_string())])
                .filter(|(_, id)| !self.ids.contains(id));
            for (field, id) in missing {
                let found = mentions(file, field, &id, Reason::NoSuchThing);
                self.problems.extend(found);
            }
        }
    }

    fn finish(mut self) -> Result<World, Vec<Problem>> {
        self.check_references();
        if !self.problems.is_empty() {
            self.problems.sort();
            return Err(self.problems);
        }
        Ok(World {
            packages: self.packages,
            teams: values(self.teams),
            genre: GenreContent::Moba(moba::Content {
                roles: values(self.roles),
                players: values(self.players),
            }),
        })
    }
}

/// Reads things into their lists, and writes down what goes wrong.
struct Reader<'a> {
    problems: &'a mut Vec<Problem>,
    ids: &'a mut BTreeSet<String>,
}

impl Reader<'_> {
    fn add<K, Raw, T>(
        &mut self,
        found: &FoundFile,
        entries: &mut Entries<K, T>,
        convert: impl Fn(Raw) -> Result<T, Reason>,
    ) where
        K: Kind + Ord,
        Raw: DeserializeOwned,
    {
        let Some(id) = Id::new(&found.name) else {
            self.problems.push(found.problem(Reason::BadFileName));
            return;
        };
        self.ids.insert(id.to_string());
        let Some(file) = found.read(self.problems) else {
            return;
        };
        let Some(raw) = parse(&file, self.problems) else {
            return;
        };
        match convert(raw) {
            Ok(value) => {
                entries.insert(id, Entry { value, file });
            }
            Err(reason) => self.problems.push(in_file(&file, reason)),
        }
    }
}

fn values<K: Ord, T>(entries: Entries<K, T>) -> BTreeMap<Id<K>, T> {
    entries
        .into_iter()
        .map(|(id, entry)| (id, entry.value))
        .collect()
}

fn in_file(file: &SourceFile, reason: Reason) -> Problem {
    Problem {
        file: file.path.clone(),
        place: None,
        field: None,
        reason,
    }
}

/// One problem for each line where a file has this id. RON forgets where a value
/// was, but an id can't be mistaken for anything else.
fn mentions(
    file: &SourceFile,
    field: &str,
    id: &str,
    reason: fn(String) -> Reason,
) -> Vec<Problem> {
    let whole = Problem {
        field: Some(field.to_owned()),
        ..in_file(file, reason(id.to_owned()))
    };
    let quoted = format!("\"{id}\"");
    let found: Vec<Problem> = file
        .text
        .lines()
        .zip(1..)
        .filter(|(text, _)| !text.trim_start().starts_with("//"))
        .filter_map(|(text, line)| {
            let (before, _) = text.split_once(&quoted)?;
            let column = before.chars().count() + 1;
            Some(Problem {
                place: Some(Place { line, column }),
                ..whole.clone()
            })
        })
        .collect();
    if found.is_empty() {
        // The id is there with an escape, such as `\u{61}`. It is still wrong.
        return vec![whole];
    }
    found
}
