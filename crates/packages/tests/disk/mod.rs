// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Packages that a test writes to a real folder.

use std::fs;
use std::io::Cursor;
use std::path::PathBuf;

use app::{NewsFact, Problem, World, WorldSource};
use domain::Locale;
use packages::Folders;
use tempfile::TempDir;

pub(crate) const MANIFEST: &str = r#"(
  format: 1,
  id: "package:base",
  title: "Base",
  version: "1.0.0",
  authors: ["Someone"],
  licence: "CC0-1.0",
  genre: Moba,
  start: (season: "2027-01-04", roster: "2026-11-16"),
)"#;

pub(crate) const REGION: &str = r#"(name: "Brazil")"#;

pub(crate) const BACKGROUND: &str = r#"(name: "Analyst", about: "Known by coaches.")"#;

pub(crate) const TEAM: &str = r#"(name: "Jacaré Esports", tag: "JAC", region: "region:brazil")"#;

pub(crate) const ROLE: &str = "(name: \"Mid\", place: 3, weights: (laning: 1))";

pub(crate) const PLAYER: &str = r#"(
  nickname: "Pavio",
  born: "2006-03-14",
  country: "BR",
  languages: {
    "pt": Native,
  },
  team: "team:jacare",
  role: "role:mid",
  skills: (
    mentality: 70, focus: 70, tilt_resistance: 70, communication: 70,
    farming: 70, reflexes: 70, accuracy: 70, kiting: 70, positioning: 70,
    improvisation: 70, support: 70, objective_control: 70, game_sense: 70,
    laning: 80,
  ),
)"#;

/// A file with one thing.
pub(crate) fn one(id: &str, text: &str) -> String {
    let (kind, _) = id.split_once(':').unwrap();
    format!("({kind}s: {{\"{id}\": {text}}})")
}

/// A mod that needs a version of the base package.
pub(crate) fn needs_base(version: &str) -> String {
    MANIFEST.replace("package:base", "package:mod").replace(
        "genre: Moba,",
        &format!("genre: Moba,\n  needs: {{\"package:base\": \"{version}\"}},"),
    )
}

pub(crate) fn locale(code: &str) -> Locale {
    Locale::new(code).unwrap()
}

pub(crate) fn fact(name: &str, number: Option<i64>) -> NewsFact {
    NewsFact::named(name, number).unwrap()
}

/// The file of a black picture.
pub(crate) fn pixels(width: u32, height: u32, format: image::ImageFormat) -> Vec<u8> {
    let mut file = Cursor::new(Vec::new());
    let picture = image::RgbImage::new(width, height);
    picture.write_to(&mut file, format).unwrap();
    file.into_inner()
}

/// Folders that the test writes and that go away with it.
pub(crate) struct Disk(TempDir);

impl Disk {
    pub(crate) fn new() -> Self {
        Self(TempDir::new().unwrap())
    }

    /// A package that has nothing wrong.
    pub(crate) fn with_base() -> Self {
        Self::without_manifest().write("base/manifest.ron", MANIFEST)
    }

    pub(crate) fn without_manifest() -> Self {
        Self::new()
            .write("base/regions/brazil.ron", one("region:brazil", REGION))
            .write(
                "base/backgrounds/analyst.ron",
                one("background:analyst", BACKGROUND),
            )
            .write("base/teams/jacare.ron", one("team:jacare", TEAM))
            .write("base/roles/mid.ron", one("role:mid", ROLE))
            .write("base/players/pavio.ron", one("player:pavio", PLAYER))
    }

    pub(crate) fn write(self, path: &str, text: impl AsRef<[u8]>) -> Self {
        let path = self.0.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
        self
    }

    pub(crate) fn folder(&self, name: &str) -> PathBuf {
        self.0.path().join(name)
    }

    pub(crate) fn load(&self, packages: &[&str]) -> Result<World, Vec<Problem>> {
        let folders = packages.iter().map(|name| self.0.path().join(name));
        let loaded = Folders(folders.collect()).load();
        loaded.map_err(|problems| {
            let short = |file: &str| {
                let path = PathBuf::from(file);
                let inside = path.strip_prefix(self.0.path()).unwrap();
                inside.to_str().unwrap().replace('\\', "/")
            };
            problems
                .into_iter()
                .map(|problem| Problem {
                    file: short(&problem.file),
                    ..problem
                })
                .collect()
        })
    }

    pub(crate) fn problems(&self, packages: &[&str]) -> Vec<Problem> {
        self.load(packages).unwrap_err()
    }

    /// The only problem of the base package.
    pub(crate) fn problem(&self) -> Problem {
        let mut problems = self.problems(&["base"]);
        assert_eq!(problems.len(), 1, "{problems:#?}");
        problems.remove(0)
    }
}

/// What is wrong with a player after changing one part of a good file.
pub(crate) fn player_with(good: &str, bad: &str) -> Problem {
    assert_eq!(PLAYER.matches(good).count(), 1, "{good}");
    Disk::with_base()
        .write(
            "base/players/pavio.ron",
            one("player:pavio", &PLAYER.replace(good, bad)),
        )
        .problem()
}

/// A text with one part changed, which has to be in it once.
pub(crate) fn changed(text: &str, good: &str, bad: &str) -> String {
    assert_eq!(text.matches(good).count(), 1, "{good}");
    text.replace(good, bad)
}
