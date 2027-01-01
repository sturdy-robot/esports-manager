// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Puts packages on top of each other and checks the result.

use std::collections::BTreeMap;
use std::path::PathBuf;

use app::{
    GenreContent, PackageId, PackageInfo, Problem, Reason, Svg, Version, World, WorldSource,
};
use domain::{
    Background, BackgroundId, BackgroundKind, Id, Kind, PlayerKind, Region, RegionKind, StartDates,
    Team, TeamKind, Tournament, TournamentKind,
};
use moba::{Player, Role, RoleKind};
use serde::Deserialize;

use crate::checked::{Check, Checked, Pairs};
use crate::convert::PlayerExtras;
use crate::files::{self, PackageFiles, SourceFile};
use crate::picture::Pictures;
use crate::piece::Piece;
use crate::{convert, raw, tournament};

/// The only version of the format so far.
const FORMAT: u32 = 1;

/// The folders of a world's packages, in order. A later one replaces things of
/// an earlier one.
#[derive(Debug)]
pub struct Folders(pub Vec<PathBuf>);

impl WorldSource for Folders {
    fn load(&self) -> Result<World, Vec<Problem>> {
        let read = self.0.iter().map(|folder| files::read(folder));
        let (packages, problems): (Vec<PackageFiles>, Vec<Vec<Problem>>) = read.unzip();
        let mut draft = Draft::default();
        for (package, problems) in packages.iter().zip(problems) {
            draft.add(package, problems);
        }
        draft.finish()
    }
}

/// A thing, and the text that a problem with it must point at.
struct Entry<'a, T> {
    value: T,
    piece: Piece<'a>,
}

type Entries<'a, K, T> = BTreeMap<Id<K>, Entry<'a, T>>;

/// Where an id was seen last.
struct Seen<'a> {
    /// The package's place in the world.
    package: usize,
    file: &'a str,
}

/// A world that may still have problems.
#[derive(Default)]
struct Draft<'a> {
    problems: Vec<Problem>,
    /// Every id, even of a broken thing. Its own problem is enough, so whatever
    /// points at it isn't reported too.
    ids: BTreeMap<String, Seen<'a>>,
    /// Some text couldn't be read at all, and nobody knows which ids it has.
    has_hidden_ids: bool,
    /// How many packages came so far.
    count: usize,
    /// Each package so far. A broken one may have no version.
    versions: BTreeMap<PackageId, Option<Version>>,
    packages: Vec<PackageInfo>,
    /// The first package's manifest, which is where the world is described.
    first: Option<&'a str>,
    start: Option<StartDates>,
    /// A manifest couldn't be read, or isn't there, so it may have had the dates.
    has_hidden_start: bool,
    regions: Entries<'a, RegionKind, Region>,
    backgrounds: Entries<'a, BackgroundKind, Background>,
    teams: Entries<'a, TeamKind, (Team, Option<Svg>)>,
    tournaments: Entries<'a, TournamentKind, (Tournament, Option<Svg>)>,
    roles: Entries<'a, RoleKind, Role>,
    players: Entries<'a, PlayerKind, (Player, PlayerExtras)>,
}

impl<'a> Draft<'a> {
    fn add(&mut self, package: &'a PackageFiles, problems: Vec<Problem>) {
        self.count += 1;
        let manifest = package.manifest.as_ref().map(Piece::whole);
        if manifest.is_none() {
            self.has_hidden_start = true;
        }
        self.first = self.first.or(manifest.map(Piece::path));
        if manifest.is_some_and(|manifest| !self.add_manifest(manifest)) {
            self.has_hidden_ids = true;
            return;
        }
        self.has_hidden_ids |= problems
            .iter()
            .any(|problem| problem.reason == Reason::Unreadable);
        self.problems.extend(problems);
        for file in &package.others {
            self.add_file(file, &package.pictures);
        }
    }

    /// Returns whether the game knows how to read the rest of the package.
    fn add_manifest(&mut self, piece: Piece<'a>) -> bool {
        let (is_known, version) = self.check_manifest(piece);
        if version.is_none() {
            self.has_hidden_start = true;
        }
        // Even a broken package is there for those that need it.
        if let Some(raw::ManifestId { id: Checked(id) }) = piece.read(&mut Vec::new()) {
            self.versions.insert(id, version);
        }
        is_known
    }

    fn check_manifest(&mut self, piece: Piece<'a>) -> (bool, Option<Version>) {
        // Only the format first: the rest of another one may look like nonsense.
        let Some(raw::ManifestFormat { format }) = piece.read(&mut self.problems) else {
            return (true, None);
        };
        if format != FORMAT {
            self.problems
                .push(piece.problem(Reason::UnknownFormat(format)));
            return (false, None);
        }
        let Some(manifest) = piece.read(&mut self.problems) else {
            return (true, None);
        };
        let convert::Manifest { needs, start, info } = convert::manifest(manifest);
        self.start = start.or(self.start);
        self.check_needs(piece, needs);
        if self.versions.contains_key(&info.id) {
            let reason = Reason::RepeatedPackage(info.id.to_string());
            self.problems.push(piece.problem(reason));
        }
        let version = info.version;
        self.packages.push(info);
        (true, Some(version))
    }

    fn check_needs(&mut self, piece: Piece<'a>, needs: BTreeMap<PackageId, Version>) {
        for (needed, oldest) in needs {
            let Some(reason) = self.unmet(&needed, oldest) else {
                continue;
            };
            if matches!(reason, Reason::MissingPackage(_)) {
                // What isn't here may have everything that seems to be missing.
                self.has_hidden_ids = true;
                self.has_hidden_start = true;
            }
            let found = piece.mentions(Some("needs"), &needed.to_string(), &reason);
            self.problems.extend(found);
        }
    }

    /// Why the packages so far aren't enough for one that needs `id`.
    fn unmet(&self, id: &PackageId, needed: Version) -> Option<Reason> {
        let Some(version) = self.versions.get(id) else {
            return Some(Reason::MissingPackage(id.to_string()));
        };
        version
            .filter(|found| *found < needed)
            .map(|found| Reason::OldPackage {
                id: id.to_string(),
                needed,
                found,
            })
    }

    fn add_file(&mut self, file: &'a SourceFile, pictures: &Pictures) {
        let whole = Piece::whole(file);
        let Some(raw::File {
            regions,
            teams,
            roles,
            players,
            backgrounds,
            tournaments,
        }) = whole.read(&mut self.problems)
        else {
            self.has_hidden_ids = true;
            return;
        };
        let mut reader = Reader {
            whole,
            package: self.count,
            problems: &mut self.problems,
            ids: &mut self.ids,
        };
        reader.add(regions, &mut self.regions, |region| {
            Ok(convert::region(region))
        });
        reader.add(backgrounds, &mut self.backgrounds, |background| {
            Ok(convert::background(background))
        });
        reader.add(teams, &mut self.teams, |team| convert::team(team, pictures));
        reader.add_parts(tournaments, &mut self.tournaments, |piece, problems| {
            tournament::read(piece, pictures, problems)
        });
        reader.add(roles, &mut self.roles, convert::role);
        reader.add(players, &mut self.players, |player| {
            convert::player(player, pictures)
        });
    }

    fn check_references(&mut self) {
        if self.has_hidden_ids {
            return;
        }
        let teams = self
            .teams
            .values()
            .map(|Entry { value, piece }| (piece, "region", value.0.region.to_string()));
        let players = self.players.values().flat_map(|Entry { value, piece }| {
            let team = value.0.team.as_ref();
            let team = team.map(|team| (piece, "team", team.to_string()));
            let role = (piece, "role", value.0.role.to_string());
            team.into_iter().chain([role])
        });
        let tournaments = self
            .tournaments
            .values()
            .flat_map(|Entry { value, piece }| {
                let region = value.0.region.as_ref();
                let region = region.map(|region| (piece, "region", region.to_string()));
                let teams = value.0.teams.as_slice().iter();
                let teams = teams.map(move |team| (piece, "teams", team.to_string()));
                region.into_iter().chain(teams)
            });
        let missing = teams
            .chain(players)
            .chain(tournaments)
            .filter(|(_, _, id)| !self.ids.contains_key(id));
        for (piece, field, id) in missing {
            let reason = Reason::NoSuchThing(id.clone());
            self.problems
                .extend(piece.mentions(Some(field), &id, &reason));
        }
    }

    /// Reports what a career can't start without.
    fn check_new_game(&mut self) {
        let is_background = |id: &String| id.parse::<BackgroundId>().is_ok();
        let has_start = self.has_hidden_start || self.start.is_some();
        let has_background = self.has_hidden_ids || self.ids.keys().any(is_background);
        let missing = [
            (has_start, Reason::NoStart),
            (has_background, Reason::NoBackground),
        ];
        let missing = missing.into_iter().filter(|(is_there, _)| !is_there);
        self.problems.extend(missing.map(|(_, reason)| Problem {
            file: self.first.unwrap_or_default().to_owned(),
            place: None,
            field: None,
            reason,
        }));
    }

    fn finish(mut self) -> Result<World, Vec<Problem>> {
        self.check_references();
        self.check_new_game();
        // Without dates there is always a problem.
        let Some(start) = self.start.filter(|_| self.problems.is_empty()) else {
            self.problems.sort();
            return Err(self.problems);
        };
        let mut logos = BTreeMap::new();
        let mut teams = BTreeMap::new();
        for (id, (team, logo)) in values(self.teams) {
            logos.extend(logo.map(|logo| (id.clone(), logo)));
            teams.insert(id, team);
        }
        let mut tournament_logos = BTreeMap::new();
        let mut tournaments = BTreeMap::new();
        for (id, (tournament, logo)) in values(self.tournaments) {
            tournament_logos.extend(logo.map(|logo| (id.clone(), logo)));
            tournaments.insert(id, tournament);
        }
        let mut pictures = BTreeMap::new();
        let mut players = BTreeMap::new();
        let mut personalities = BTreeMap::new();
        for (id, (player, extras)) in values(self.players) {
            let PlayerExtras {
                picture,
                personality,
            } = extras;
            pictures.extend(picture.map(|picture| (id.clone(), picture)));
            personalities.extend(personality.map(|personality| (id.clone(), personality)));
            players.insert(id, player);
        }
        Ok(World {
            packages: self.packages,
            start,
            backgrounds: values(self.backgrounds),
            regions: values(self.regions),
            teams,
            logos,
            tournaments,
            tournament_logos,
            pictures,
            personalities,
            genre: GenreContent::Moba(moba::Content {
                roles: values(self.roles),
                players,
            }),
        })
    }
}

/// Reads the things of one file into their lists, and writes down what goes wrong.
struct Reader<'a, 'draft> {
    whole: Piece<'a>,
    package: usize,
    problems: &'draft mut Vec<Problem>,
    ids: &'draft mut BTreeMap<String, Seen<'a>>,
}

impl<'a> Reader<'a, '_> {
    fn add<K, Raw, T>(
        &mut self,
        things: raw::Things<'a>,
        entries: &mut Entries<'a, K, T>,
        convert: impl Fn(Raw) -> Result<T, Reason>,
    ) where
        K: Kind + Ord,
        Id<K>: Check,
        Raw: Deserialize<'a>,
    {
        self.add_parts(things, entries, |piece, problems| {
            convert(piece.read(problems)?)
                .map_err(|reason| problems.push(piece.problem(reason)))
                .ok()
        });
    }

    /// For things that are too big to read in one go.
    fn add_parts<K, T>(
        &mut self,
        Pairs(things): raw::Things<'a>,
        entries: &mut Entries<'a, K, T>,
        read: impl Fn(Piece<'a>, &mut Vec<Problem>) -> Option<T>,
    ) where
        K: Kind + Ord,
        Id<K>: Check,
    {
        for (id, thing) in things {
            let id = self.add_id(self.whole.part(id));
            let piece = self.whole.part(thing);
            let value = read(piece, self.problems);
            // Whatever isn't there already has its own problem.
            entries.extend(
                id.zip(value)
                    .map(|(id, value)| (id, Entry { value, piece })),
            );
        }
    }

    fn add_id<K: Kind>(&mut self, piece: Piece<'a>) -> Option<Id<K>>
    where
        Id<K>: Check,
    {
        let Checked(id): Checked<Id<K>> = piece.read(self.problems)?;
        let text = id.to_string();
        let seen = Seen {
            package: self.package,
            file: piece.path(),
        };
        if let Some(first) = self.ids.insert(text.clone(), seen)
            && first.package == self.package
        {
            let reason = Reason::SameId {
                id: text.clone(),
                first: first.file.to_owned(),
            };
            self.problems.extend(piece.mentions(None, &text, &reason));
        }
        Some(id)
    }
}

fn values<K: Ord, T>(entries: Entries<'_, K, T>) -> BTreeMap<Id<K>, T> {
    entries
        .into_iter()
        .map(|(id, entry)| (id, entry.value))
        .collect()
}
