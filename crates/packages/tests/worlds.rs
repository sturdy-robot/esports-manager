// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Loads worlds from real folders, right and wrong ones.

#[cfg(test)]
mod disk;

use std::path::PathBuf;

use app::{
    GenreContent, Grammar, Place, Problem, Reason, Rule, ValueType, World, WorldSource, validate,
};
use packages::Folders;

use disk::{Disk, MANIFEST, PLAYER, TEAM, player_with};

fn at(line: usize, column: usize) -> Place {
    Place { line, column }
}

fn moba(world: World) -> moba::Content {
    let GenreContent::Moba(content) = world.genre;
    content
}

// spec: PKGE-001
#[test]
fn the_sample_is_a_good_world() {
    let sample = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/sample");
    let folders = Folders(vec![sample]);
    let summary = validate(&folders).unwrap();
    assert_eq!(summary.packages[0].title.to_string(), "Sample");
    assert_eq!((summary.teams, summary.players), (2, 11));

    let content = moba(folders.load().unwrap());
    let ovr = |id: &str| {
        let player = &content.players[&id.parse().unwrap()];
        content.roles[&player.role].ovr(&player.skills)
    };
    // The numbers in the approved picture of the Squad screen.
    let squad = ["tijolo", "cipo", "pavio", "gatilho", "abraco"];
    let shown = squad.map(|name| ovr(&format!("player:{name}")));
    assert_eq!(shown, [78, 81, 86, 83, 76]);
}

// spec: PKGE-002
#[test]
fn a_skill_outside_its_limits_says_where_it_is() {
    let expected = Problem {
        file: "base/players/pavio.ron".to_owned(),
        place: Some(at(14, 13)),
        field: Some("skills.laning".to_owned()),
        reason: Reason::NotAllowed {
            rule: Rule::Skill { least: 1, most: 99 },
            found: "120".to_owned(),
        },
    };
    assert_eq!(player_with("laning: 80", "laning: 120"), expected);
}

// spec: PKGE-003
#[test]
fn a_misspelled_field_lists_the_real_ones() {
    let problem = player_with("nickname", "nicknam");
    assert_eq!(problem.place, Some(at(2, 3)));
    let Reason::UnknownField { found, known } = problem.reason else {
        panic!("{problem:?}");
    };
    assert_eq!(found, "nicknam");
    assert!(known.contains(&"nickname".to_owned()));
}

// spec: PKGE-004
#[test]
fn a_mod_that_points_at_nothing_is_named() {
    let lost = PLAYER.replace("team:jacare", "team:nobody");
    let disk = Disk::with_base()
        .write("mod/manifest.ron", MANIFEST.replace("base", "mod"))
        .write(
            "mod/players/lost.ron",
            format!("// \"team:nobody\"\n{lost}"),
        );
    let expected = Problem {
        file: "mod/players/lost.ron".to_owned(),
        place: Some(at(9, 9)),
        field: Some("team".to_owned()),
        reason: Reason::NoSuchThing("team:nobody".to_owned()),
    };
    assert_eq!(disk.problems(&["base", "mod"]), [expected]);
}

#[test]
fn an_escape_cannot_hide_an_id_that_points_at_nothing() {
    let problem = player_with("role:mid", r"role:m\u{69}ddle");
    assert_eq!(
        problem.reason,
        Reason::NoSuchThing("role:middle".to_owned())
    );
    assert_eq!(problem.place, None);
}

// spec: PKGE-005
#[test]
fn every_broken_file_is_listed() {
    let problems = Disk::with_base()
        .write("base/teams/jacare.ron", "(name: 3)")
        .write("base/roles/mid.ron", "(")
        .problems(&["base"]);
    let files: Vec<&str> = problems.iter().map(|problem| &*problem.file).collect();
    // The player points at both, and that isn't a second mistake.
    assert_eq!(files, ["base/roles/mid.ron", "base/teams/jacare.ron"]);
}

// spec: PKGE-006
#[test]
fn a_later_package_replaces_a_thing() {
    let world = Disk::with_base()
        .write("mod/manifest.ron", MANIFEST.replace("base", "mod"))
        .write(
            "mod/teams/jacare.ron",
            r#"(name: "Old Jacaré", tag: "OLD")"#,
        )
        .load(&["base", "mod"])
        .unwrap();
    let names: Vec<String> = world
        .teams
        .values()
        .map(|team| team.name.to_string())
        .collect();
    assert_eq!(names, ["Old Jacaré"]);
}

// spec: PKGE-007
#[test]
fn an_unknown_folder_or_file_is_named() {
    let known = ["manifest.ron", "teams", "roles", "players"].map(str::to_owned);
    let disk = Disk::with_base().write("base/player/pavio.ron", PLAYER);
    let problem = disk.problem();
    assert_eq!(problem.file, "base/player");
    let known = known.to_vec();
    assert_eq!(problem.reason, Reason::UnknownFile { known });

    let disk = Disk::with_base().write("base/teams/jacare.json", TEAM);
    assert_eq!(disk.problem().reason, Reason::NotRon);
}

#[test]
fn files_for_people_are_left_alone() {
    let disk = Disk::with_base()
        .write("base/README.md", "Hello")
        .write("base/LICENSE.txt", "Free")
        .write("base/.git/HEAD", "x")
        .write("base/teams/README.md", "Hello");
    assert!(disk.load(&["base"]).is_ok());
}

// spec: PKGE-008
#[test]
fn a_package_says_what_it_needs() {
    let needs = "genre: Moba,\n  needs: [\"package:base\"],";
    let manifest = MANIFEST.replace("package:base", "package:mod");
    let disk = Disk::with_base().write("mod/manifest.ron", manifest.replace("genre: Moba,", needs));
    let expected = Problem {
        file: "mod/manifest.ron".to_owned(),
        place: Some(at(9, 11)),
        field: Some("needs".to_owned()),
        reason: Reason::MissingPackage("package:base".to_owned()),
    };
    assert_eq!(disk.problems(&["mod"]), std::slice::from_ref(&expected));
    assert_eq!(disk.problems(&["mod", "base"]), [expected]);
    assert!(disk.load(&["base", "mod"]).is_ok());
}

// spec: PKGE-009
#[test]
fn a_key_written_twice_is_on_its_second_line() {
    let twice = "\"pt\": Native,\n    \"pt\": Basic,";
    let problem = player_with("\"pt\": Native,", twice);
    assert_eq!(problem.place.map(|place| place.line), Some(7));
    assert_eq!(problem.reason, Reason::Repeated("pt".to_owned()));
}

#[test]
fn each_rule_is_checked_and_named() {
    let cases = [
        ("Pavio", " ", Rule::Name { most: 40 }),
        ("2006-03-14", "2006-02-29", Rule::Date),
        ("2006-03-14", "2006-03-14T10:00", Rule::Date),
        ("2006-03-14", "20060314", Rule::Date),
        ("BR", "Brazil", Rule::Country),
        ("pt", "PT", Rule::Language),
        ("team:jacare", "jacare", Rule::TeamId),
        ("role:mid", "team:mid", Rule::RoleId),
    ];
    for (good, bad, rule) in cases {
        let found = bad.to_owned();
        let reason = player_with(good, bad).reason;
        assert_eq!(reason, Reason::NotAllowed { rule, found });
    }

    let found = "jac".to_owned();
    let tag = Disk::with_base().write("base/teams/jacare.ron", TEAM.replace("JAC", "jac"));
    let rule = Rule::Tag;
    assert_eq!(tag.problem().reason, Reason::NotAllowed { rule, found });

    let found = "base".to_owned();
    let id = MANIFEST.replace("package:base", "base");
    let id = Disk::with_base().write("base/manifest.ron", id);
    let rule = Rule::PackageId;
    assert_eq!(id.problem().reason, Reason::NotAllowed { rule, found });
}

#[test]
fn each_mistake_in_the_text_has_its_own_reason() {
    let missing = Reason::MissingField("nickname".to_owned());
    let twice = Reason::Repeated("country".to_owned());
    let levels = ["VeryBasic", "Basic", "Good", "Fluent", "Native"].map(str::to_owned);
    let level = Reason::UnknownOption {
        found: "Great".to_owned(),
        known: levels.to_vec(),
    };
    let cases = [
        ("\"Pavio\",", "\"Pavio\"", Reason::Grammar(Grammar::Comma)),
        (
            "laning: 80,\n  ),\n)",
            "laning: 80,\n  ),\n) x",
            Reason::Grammar(Grammar::ExtraText),
        ),
        ("nickname: \"Pavio\",", "", missing),
        (
            "country: \"BR\",",
            "country: \"BR\", country: \"BR\",",
            twice,
        ),
        ("Native", "Great", level),
        (
            "laning: 80",
            "laning: \"80\"",
            Reason::WrongType(ValueType::Number),
        ),
        (
            "laning: 80",
            "laning: 99999999999999999999",
            Reason::NumberTooFar,
        ),
        ("\"Pavio\"", "7", Reason::WrongType(ValueType::Text)),
        (
            "{\n    \"pt\": Native,\n  }",
            "[]",
            Reason::WrongType(ValueType::Map),
        ),
    ];
    for (good, bad, reason) in cases {
        assert_eq!(player_with(good, bad).reason, reason, "{bad}");
    }

    let reason_of = |path, text| Disk::with_base().write(path, text).problem().reason;
    let team = "base/teams/jacare.ron";
    assert_eq!(
        reason_of(team, "(name: \"Jac"),
        Reason::Grammar(Grammar::Quote)
    );
    assert_eq!(
        reason_of(team, "(name: \"J\", tag: @)"),
        Reason::WrongType(ValueType::Text)
    );
    assert_eq!(reason_of(team, "[]"), Reason::WrongType(ValueType::Fields));
    let authors = MANIFEST.replace("[\"Someone\"]", "\"Someone\"");
    let manifest = "base/manifest.ron";
    assert_eq!(
        reason_of(manifest, &authors),
        Reason::WrongType(ValueType::List)
    );
}

#[test]
fn a_mistake_outside_any_field_names_none() {
    let comma = player_with("\"Pavio\",", "\"Pavio\"");
    assert_eq!(comma.field, None);
    let whole = Disk::with_base().write("base/teams/jacare.ron", "[]");
    assert_eq!(whole.problem().field, None);
}

#[test]
fn a_file_that_is_not_text_is_named() {
    let disk = Disk::with_base().write("base/teams/jacare.ron", [0xff, 0xfe]);
    assert_eq!(disk.problem().reason, Reason::Unreadable);
    let nowhere = Problem {
        file: "nowhere".to_owned(),
        place: None,
        field: None,
        reason: Reason::Unreadable,
    };
    assert_eq!(disk.problems(&["nowhere"]), [nowhere]);
}

#[test]
fn a_file_name_must_be_an_id() {
    let disk = Disk::with_base().write("base/teams/Jacaré.ron", TEAM);
    assert_eq!(disk.problem().reason, Reason::BadFileName);
}

#[test]
fn a_role_needs_a_weight() {
    let disk = Disk::with_base().write("base/roles/mid.ron", "(place: 3, weights: ())");
    assert_eq!(disk.problem().reason, Reason::NoWeights);
}

#[test]
fn a_package_needs_a_manifest_of_a_known_format() {
    let disk = Disk::new().write("base/teams/jacare.ron", TEAM);
    assert_eq!(disk.problem().reason, Reason::NoManifest);

    let older = MANIFEST.replace("  format: 1,\n", "");
    let disk = Disk::with_base().write("base/manifest.ron", older);
    let missing = Reason::MissingField("format".to_owned());
    assert_eq!(disk.problem().reason, missing);
}

// spec: PKGE-010
#[test]
fn a_newer_package_is_one_problem_and_not_one_for_each_file() {
    let newer = r#"(format: 2, id: "package:base", something_new: 5)"#;
    let needs = "genre: Moba,\n  needs: [\"package:base\"],";
    let manifest = MANIFEST.replace("package:base", "package:mod");
    let problems = Disk::new()
        .write("base/manifest.ron", newer)
        .write("base/teams/jacare.ron", "(full_name: 5)")
        .write("mod/manifest.ron", manifest.replace("genre: Moba,", needs))
        .write("mod/players/pavio.ron", PLAYER)
        .problems(&["base", "mod"]);
    assert_eq!(problems.len(), 1, "{problems:#?}");
    assert_eq!(problems[0].reason, Reason::UnknownFormat(2));
}

#[test]
fn a_broken_manifest_still_counts_for_those_that_need_it() {
    let needs = "genre: Moba,\n  needs: [\"package:base\"],";
    let manifest = MANIFEST.replace("package:base", "package:mod");
    let problems = Disk::with_base()
        .write("base/manifest.ron", MANIFEST.replace("title", "titel"))
        .write("mod/manifest.ron", manifest.replace("genre: Moba,", needs))
        .problems(&["base", "mod"]);
    let files: Vec<&str> = problems.iter().map(|problem| &*problem.file).collect();
    assert_eq!(files, ["base/manifest.ron"]);
}

#[test]
fn a_file_from_a_windows_editor_is_read() {
    let disk = Disk::with_base().write("base/teams/jacare.ron", format!("\u{feff}{TEAM}"));
    assert!(disk.load(&["base"]).is_ok());
}

#[test]
fn a_package_is_in_a_world_once() {
    let problems = Disk::with_base().problems(&["base", "base"]);
    let repeated = Reason::RepeatedPackage("package:base".to_owned());
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].reason, repeated);
}
