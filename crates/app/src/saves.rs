// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use domain::{Date, Name, Team, TeamId};
use serde::Serialize;
use specta::Type;

use crate::{BrokenSave, NotSaved, PackageId, Save, Svg, TeamSummary, Version, career, squad};

/// What a save is called.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveName {
    /// The start of a career.
    FirstDay,
    /// The game made it at the end of a day, and will replace it.
    Automatic,
    /// The user named it.
    Own(Name),
}

/// What the game can tell about a save without reading all of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveSummary {
    /// Every save of a career has the same number, and no other career has it.
    pub career: u64,
    /// When it was made, in milliseconds since 1970.
    pub made: i64,
    /// What it is called.
    pub name: SaveName,
    /// The packages of its world, in order.
    pub world: Vec<SavedPackage>,
    /// The coach's name.
    pub coach: Name,
    /// The id of the user's team.
    pub team_id: TeamId,
    /// The user's team.
    pub team: Team,
    /// The logo of that team.
    pub logo: Option<Svg>,
    /// The day it is in the game.
    pub today: Date,
}

/// A package that a save copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedPackage {
    /// Its id.
    pub id: PackageId,
    /// The name people see.
    pub title: Name,
    /// Its version when the career began.
    pub version: Version,
}

/// One save of this game, and what the game can tell about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptSave {
    /// Tells it from every other save.
    pub id: String,
    /// Why it can't be read, if that fails.
    pub summary: Result<SaveSummary, BrokenSave>,
}

/// Everything that Load game shows.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct SavedGames {
    /// The career with the newest save comes first.
    pub careers: Vec<SavedCareer>,
    /// The saves whose career is unknown.
    pub unreadable: Vec<UnreadableSave>,
    /// How many letters the name of a save can have.
    pub longest_name: u32,
}

/// One career, as it is in its newest save.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct SavedCareer {
    /// Tells it from every other career.
    pub id: String,
    /// The coach's name.
    pub coach: String,
    /// The user's team.
    pub team: TeamSummary,
    /// The packages of its world, in order.
    pub world: Vec<WorldPart>,
    /// The newest one comes first. There is at least one.
    pub saves: Vec<SavedGame>,
}

/// A package that a career was made from. The career doesn't need it any more.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct WorldPart {
    /// Its id, such as `package:base`.
    pub id: String,
    /// The name people see.
    pub title: String,
    /// Its version when the career began.
    pub version: String,
    /// Whether the game has this package now, in any version.
    pub is_installed: bool,
}

/// One save of a career.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct SavedGame {
    /// Tells it from every other save.
    pub id: String,
    /// What it is called.
    pub title: SaveTitle,
    /// The day it is in the game, such as `2027-02-10`.
    pub today: String,
    /// When it was made, in seconds since 1970.
    pub made: u32,
}

/// What a save is called. The page translates the names that the game gives.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum SaveTitle {
    /// See [`SaveName::FirstDay`].
    FirstDay,
    /// See [`SaveName::Automatic`].
    Automatic,
    /// The name that the user gave it.
    Own(String),
}

/// A save that says too little to know its career.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct UnreadableSave {
    /// Its id, which is also the name of its file.
    pub id: String,
    /// What is wrong, in English, for a bug report.
    pub detail: String,
}

/// Sorts every save into its career. `installed` is what the game has now.
#[must_use]
pub fn saved_games(kept: Vec<KeptSave>, installed: &BTreeSet<PackageId>) -> SavedGames {
    let mut careers: BTreeMap<u64, Vec<(String, SaveSummary)>> = BTreeMap::new();
    let mut unreadable = Vec::new();
    for KeptSave { id, summary } in kept {
        match summary {
            Ok(summary) => careers
                .entry(summary.career)
                .or_default()
                .push((id, summary)),
            Err(BrokenSave { detail }) => unreadable.push(UnreadableSave { id, detail }),
        }
    }
    let mut careers: Vec<_> = careers.into_values().collect();
    for saves in &mut careers {
        saves.sort_by_key(|(_, save)| Reverse(save.made));
    }
    let newest = |saves: &[(String, SaveSummary)]| saves.first().map(|(_, save)| save.made);
    careers.sort_by_key(|saves| Reverse(newest(saves)));
    SavedGames {
        careers: careers
            .iter()
            .filter_map(|saves| saved_career(saves, installed))
            .collect(),
        unreadable,
        longest_name: u32::try_from(Name::MOST).unwrap_or(u32::MAX),
    }
}

fn saved_career(
    saves: &[(String, SaveSummary)],
    installed: &BTreeSet<PackageId>,
) -> Option<SavedCareer> {
    let (_, newest) = saves.first()?;
    let world = newest.world.iter().map(|package| WorldPart {
        id: package.id.to_string(),
        title: package.title.to_string(),
        version: package.version.to_string(),
        is_installed: installed.contains(&package.id),
    });
    Some(SavedCareer {
        id: career_id(newest.career),
        coach: newest.coach.to_string(),
        team: TeamSummary::new(&newest.team_id, &newest.team, newest.logo.as_ref()),
        world: world.collect(),
        saves: saves.iter().map(saved_game).collect(),
    })
}

/// How the page knows a career.
#[must_use]
pub fn career_id(career: u64) -> String {
    format!("{career:016x}")
}

fn saved_game((id, save): &(String, SaveSummary)) -> SavedGame {
    SavedGame {
        id: id.clone(),
        title: match &save.name {
            SaveName::FirstDay => SaveTitle::FirstDay,
            SaveName::Automatic => SaveTitle::Automatic,
            SaveName::Own(name) => SaveTitle::Own(name.to_string()),
        },
        today: save.today.to_string(),
        made: u32::try_from(save.made / 1000).unwrap_or_default(),
    }
}

/// Reads what the first page of a career needs, so a damaged save never
/// replaces the career in progress.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn check_save(save: &mut impl Save) -> Result<(), BrokenSave> {
    career(save)?;
    squad(save)?;
    Ok(())
}

/// Why a save kept its old name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum NotRenamed {
    /// The name is empty or too long.
    BadName,
    /// The disk has no space left.
    Full,
    /// The save couldn't be written for another reason.
    Refused,
}

impl From<NotSaved> for NotRenamed {
    fn from(reason: NotSaved) -> Self {
        match reason {
            NotSaved::Full => Self::Full,
            NotSaved::Refused => Self::Refused,
        }
    }
}

/// The name that the user typed for a save.
///
/// # Errors
///
/// Returns an error if it is empty or too long.
pub fn save_name(typed: &str) -> Result<Name, NotRenamed> {
    Name::new(typed.trim()).ok_or(NotRenamed::BadName)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use domain::{Name, Tag, Team};

    use super::{
        KeptSave, NotRenamed, SaveName, SaveSummary, SaveTitle, SavedPackage, UnreadableSave,
        check_save, save_name, saved_games,
    };
    use crate::NotSaved;
    use crate::save::fake::{Broken, OneTeam, broken};
    use crate::test_world::content;

    fn save(id: &str, career: u64, made: i64, coach: &str) -> KeptSave {
        let name = |text| Name::new(text).unwrap();
        let package = |id: &str| SavedPackage {
            id: id.parse().unwrap(),
            title: name("A world"),
            version: "1.2.3".parse().unwrap(),
        };
        KeptSave {
            id: id.to_owned(),
            summary: Ok(SaveSummary {
                career,
                made,
                name: SaveName::Automatic,
                world: vec![package("package:base"), package("package:mod")],
                coach: name(coach),
                team_id: "team:us".parse().unwrap(),
                team: Team {
                    name: name("Us"),
                    tag: Tag::new("US").unwrap(),
                    region: "region:brazil".parse().unwrap(),
                    colour: None,
                    genders: domain::WordGenders::default(),
                },
                logo: None,
                today: "2027-02-10".parse().unwrap(),
            }),
        }
    }

    #[test]
    fn saves_are_in_their_career_and_the_newest_comes_first() {
        let kept = vec![
            save("a", 1, 1_000, "Old"),
            save("b", 2, 5_000, "Rafa"),
            save("c", 1, 9_999, "New"),
            save("d", 1, 4_000, "Old"),
        ];
        let games = saved_games(kept, &BTreeSet::new());
        let order: Vec<_> = games
            .careers
            .iter()
            .map(|career| {
                let saves: Vec<_> = career.saves.iter().map(|save| save.id.as_str()).collect();
                (career.id.as_str(), career.coach.as_str(), saves)
            })
            .collect();
        let expected = [
            ("0000000000000001", "New", vec!["c", "d", "a"]),
            ("0000000000000002", "Rafa", vec!["b"]),
        ];
        assert_eq!(order, expected);
        let newest = games.careers.first().unwrap().saves.first().unwrap();
        assert_eq!((newest.made, newest.today.as_str()), (9, "2027-02-10"));
        assert_eq!(games.longest_name, 40);
    }

    /// spec: GAME-005
    #[test]
    fn a_career_says_which_parts_of_its_world_are_installed() {
        let installed = BTreeSet::from(["package:mod".parse().unwrap()]);
        let games = saved_games(vec![save("a", 1, 1, "Rafa")], &installed);
        let world = &games.careers.first().unwrap().world;
        let parts: Vec<_> = world
            .iter()
            .map(|part| (part.id.as_str(), part.version.as_str(), part.is_installed))
            .collect();
        assert_eq!(
            parts,
            [
                ("package:base", "1.2.3", false),
                ("package:mod", "1.2.3", true)
            ]
        );
    }

    #[test]
    fn the_game_gives_some_names_and_the_user_others() {
        for (name, title) in [
            (SaveName::FirstDay, SaveTitle::FirstDay),
            (SaveName::Automatic, SaveTitle::Automatic),
            (
                SaveName::Own(Name::new("Derby").unwrap()),
                SaveTitle::Own("Derby".to_owned()),
            ),
        ] {
            let mut kept = save("a", 1, 1, "Rafa");
            kept.summary.as_mut().unwrap().name = name;
            let games = saved_games(vec![kept], &BTreeSet::new());
            let first = games.careers.first().unwrap().saves.first().unwrap();
            assert_eq!(first.title, title);
        }
    }

    #[test]
    fn a_save_that_says_nothing_is_in_no_career() {
        let kept = vec![KeptSave {
            id: "a".to_owned(),
            summary: Err(broken()),
        }];
        let games = saved_games(kept, &BTreeSet::new());
        assert_eq!(games.careers, []);
        let expected = UnreadableSave {
            id: "a".to_owned(),
            detail: broken().detail,
        };
        assert_eq!(games.unreadable, [expected]);
    }

    #[test]
    fn a_save_is_checked_before_it_opens() {
        assert_eq!(check_save(&mut OneTeam::us(None, content([]))), Ok(()));
        assert_eq!(check_save(&mut Broken), Err(broken()));
    }

    #[test]
    fn a_name_has_1_to_40_letters() {
        assert_eq!(save_name("  Derby "), Ok(Name::new("Derby").unwrap()));
        assert_eq!(save_name("  "), Err(NotRenamed::BadName));
        assert_eq!(save_name(&"a".repeat(41)), Err(NotRenamed::BadName));
    }

    #[test]
    fn a_full_disk_says_so() {
        assert_eq!(NotRenamed::from(NotSaved::Full), NotRenamed::Full);
        assert_eq!(NotRenamed::from(NotSaved::Refused), NotRenamed::Refused);
    }
}
