// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Loads worlds from real folders, right and wrong ones.

#[cfg(test)]
#[expect(dead_code, reason = "each test file uses a part of it")]
mod disk;

use std::path::PathBuf;

use app::{
    BadPicture, GenreContent, Grammar, Image, ImageFormat, Place, Problem, Reason, Rule, ValueType,
    World, WorldSource, validate,
};
use domain::{Effect, Pronouns};
use packages::Folders;

use disk::{
    BACKGROUND, Disk, MANIFEST, PLAYER, REGION, ROLE, TEAM, needs_base, one, pixels, player_with,
};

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

#[test]
fn a_background_can_have_effects() {
    let effects = |background: &str| {
        let disk = Disk::with_base().write(
            "base/backgrounds/analyst.ron",
            one("background:analyst", background),
        );
        let world = disk.load(&["base"]).unwrap();
        world.backgrounds.into_values().next().unwrap().effects
    };
    assert_eq!(effects(BACKGROUND), [].into());
    let names = Effect::ALL.map(|effect| format!("{effect:?}")).join(", ");
    let everything = BACKGROUND.replace(')', &format!(", effects: [{names}])"));
    assert_eq!(effects(&everything), Effect::ALL.into());
    let one = BACKGROUND.replace(')', ", effects: [LoseFans])");
    assert_eq!(effects(&one), [Effect::LoseFans].into());
}

// spec: PKGE-026
#[test]
fn a_player_can_leave_out_their_pronouns() {
    let sample = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/sample");
    let content = moba(Folders(vec![sample]).load().unwrap());
    let pronouns = ["tijolo", "cipo", "pavio", "abraco"].map(|name| {
        let id = format!("player:{name}").parse().unwrap();
        content.players[&id].person.pronouns
    });
    let expected = [Pronouns::She, Pronouns::He, Pronouns::They, Pronouns::They];
    assert_eq!(pronouns, expected);
}

// spec: PLYR-016
#[test]
fn a_package_can_say_what_a_player_is_like() {
    let sample = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/sample");
    let world = Folders(vec![sample]).load().unwrap();
    let like = world.personalities[&"player:tijolo".parse().unwrap()];
    let values = [
        like.ambition,
        like.loyalty,
        like.temper,
        like.work_ethic,
        like.ego,
        like.sociability,
    ];
    assert_eq!(values.map(u8::from), [1, 2, 3, 97, 98, 99]);
    // Nobody else says it.
    assert_eq!(world.personalities.len(), 1);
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
            format!("// \"team:nobody\"\n{}", one("player:lost", &lost)),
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
fn only_text_nobody_could_read_can_hide_an_id() {
    let lost = one("player:lost", &PLAYER.replace("team:jacare", "team:nobody"));
    let disk = Disk::with_base().write("base/lost.ron", lost);
    let missing = Reason::NoSuchThing("team:nobody".to_owned());

    let disk = disk.write("base/notes.txt", "Hello");
    let reasons = disk
        .problems(&["base"])
        .into_iter()
        .map(|found| found.reason);
    assert_eq!(reasons.collect::<Vec<_>>(), [missing, Reason::NotRon]);

    let disk = disk.write("base/more.ron", [0xff, 0xfe]);
    let reasons = disk
        .problems(&["base"])
        .into_iter()
        .map(|found| found.reason);
    assert_eq!(
        reasons.collect::<Vec<_>>(),
        [Reason::Unreadable, Reason::NotRon]
    );

    let disk = disk
        .write("mod/manifest.ron", needs_base("1.0.0"))
        .write("mod/broken.ron", [0xff, 0xfe]);
    assert_eq!(disk.problems(&["base", "mod"]).len(), 3);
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
        .write("base/teams/jacare.ron", one("team:jacare", "(name: 3)"))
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
            one("team:jacare", &TEAM.replace("Jacaré Esports", "Old Jacaré")),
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
fn a_misspelled_list_shows_the_real_ones() {
    let text = one("player:pavio", PLAYER).replace("players:", "player:");
    let problem = Disk::with_base()
        .write("base/players/pavio.ron", text)
        .problem();
    assert_eq!(problem.place, Some(at(1, 2)));
    let known = [
        "regions",
        "teams",
        "roles",
        "players",
        "backgrounds",
        "tournaments",
        "portals",
        "scenes",
        "storylines",
        "excerpts",
        "quotes",
        "stories",
    ]
    .map(str::to_owned)
    .to_vec();
    let found = "player".to_owned();
    assert_eq!(problem.reason, Reason::UnknownField { found, known });
}

#[test]
fn a_file_the_game_does_not_read_is_named() {
    let problem = Disk::with_base()
        .write("base/teams/more/chaleira.json", TEAM)
        .problem();
    assert_eq!(problem.file, "base/teams/more/chaleira.json");
    assert_eq!(problem.reason, Reason::NotRon);
}

// spec: PKGE-011
#[test]
fn files_and_folders_can_have_any_name() {
    let lists = [
        one("region:brazil", REGION),
        one("background:analyst", BACKGROUND),
        one("team:jacare", TEAM),
        one("role:mid", ROLE),
        one("player:pavio", PLAYER),
    ];
    let inside = lists.each_ref().map(|list| &list[1..list.len() - 1]);
    let together = Disk::new().write("base/manifest.ron", MANIFEST).write(
        "base/Everything I made.ron",
        format!("({})", inside.join(", ")),
    );
    let [region, background, team, role, player] = lists;
    let apart = Disk::new()
        .write("base/manifest.ron", MANIFEST)
        .write("base/where.ron", region)
        .write("base/who/where.ron", background)
        .write("base/a/b/Seleção.ron", team)
        .write("base/a/roles.ron", role)
        .write("base/teams/x.ron", player)
        .write("base/empty.ron", "()");
    let world = apart.load(&["base"]).unwrap();
    assert_eq!(world.teams.len(), 1);
    assert_eq!(together.load(&["base"]).unwrap(), world);
}

// spec: PKGE-012
#[test]
fn an_id_is_in_a_package_once() {
    let disk = Disk::with_base().write("base/squad.ron", one("player:pavio", PLAYER));
    let problem = disk.problem();
    assert_eq!(problem.file, "base/squad.ron");
    assert_eq!(problem.place, Some(at(1, 12)));
    let Reason::SameId { id, first } = problem.reason else {
        panic!("{problem:?}");
    };
    assert_eq!(id, "player:pavio");
    assert!(first.ends_with("pavio.ron"), "{first}");
}

#[test]
fn an_id_is_in_a_file_once() {
    let twice = r#"(teams: {
      "team:jacare": (name: "Jacaré", tag: "JAC", region: "region:brazil"),
      // "team:jacare" again
      "team:jacare": (name: "Jacaré", tag: "JAC", region: "region:brazil"),
    })"#;
    let problem = Disk::with_base()
        .write("base/teams/jacare.ron", twice)
        .problem();
    assert_eq!(problem.place, Some(at(4, 7)));
    assert!(
        matches!(problem.reason, Reason::SameId { .. }),
        "{problem:?}"
    );
}

// spec: PKGE-013
#[test]
fn each_thing_in_a_file_shows_its_mistake() {
    let good = r#"(teams: {
      "team:jacare": (name: "Jacaré", tag: "jac"), "team:b": (name: "É", tag: "b"),
      // The next one is good.
      "team:c": (name: "C", tag: "CC", region: "region:brazil"),
      "team:D": (
        name: "D",
        tag: "d",
      ),
    })"#;
    let problems = Disk::with_base()
        .write("base/teams/jacare.ron", good)
        .problems(&["base"]);
    let places: Vec<Option<Place>> = problems.iter().map(|problem| problem.place).collect();
    // RON points at the first character after the quote.
    let expected = [at(2, 45), at(2, 80), at(5, 8), at(7, 15)].map(Some);
    assert_eq!(places, expected);
}

#[test]
fn players_in_one_file_do_not_share_their_mistakes() {
    let lost = PLAYER.replace("team:jacare", "team:nobody");
    let both = format!("(players: {{\"player:a\": {lost},\n\"player:b\": {lost}}})");
    let problems = Disk::with_base()
        .write("base/more.ron", both)
        .problems(&["base"]);
    let lines: Vec<usize> = problems
        .iter()
        .filter_map(|problem| Some(problem.place?.line))
        .collect();
    assert_eq!(lines, [8, 24]);
}

#[test]
fn files_for_people_are_left_alone() {
    let disk = Disk::with_base()
        .write("base/README.md", "Hello")
        .write("base/LICENSE.txt", "Free")
        .write("base/LICENSES/MIT.txt", "Free")
        .write("base/.git/HEAD", "x")
        .write("base/teams/README.md", "Hello");
    assert!(disk.load(&["base"]).is_ok());
}

// spec: PKGE-008
#[test]
fn a_package_says_what_it_needs() {
    let disk = Disk::with_base().write("mod/manifest.ron", needs_base("1.0.0"));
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

// spec: PKGE-014
#[test]
fn a_needed_package_can_be_too_old() {
    let load = |version| {
        Disk::with_base()
            .write(
                "base/manifest.ron",
                MANIFEST.replace("\"1.0.0\"", &format!("\"{version}\"")),
            )
            .write("mod/manifest.ron", needs_base("1.2.0"))
            .load(&["base", "mod"])
    };
    let expected = Problem {
        file: "mod/manifest.ron".to_owned(),
        place: Some(at(9, 11)),
        field: Some("needs".to_owned()),
        reason: Reason::OldPackage {
            id: "package:base".to_owned(),
            needed: "1.2.0".parse().unwrap(),
            found: "1.1.9".parse().unwrap(),
        },
    };
    assert_eq!(load("1.1.9").unwrap_err(), [expected]);
    assert!(load("1.2.0").is_ok());
    assert!(load("1.10.0").is_ok());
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
    let tag = Disk::with_base().write(
        "base/teams/jacare.ron",
        one("team:jacare", &TEAM.replace("JAC", "jac")),
    );
    let rule = Rule::Tag;
    assert_eq!(tag.problem().reason, Reason::NotAllowed { rule, found });

    let found = "base".to_owned();
    let id = MANIFEST.replace("package:base", "base");
    let id = Disk::with_base().write("base/manifest.ron", id);
    let rule = Rule::PackageId;
    assert_eq!(id.problem().reason, Reason::NotAllowed { rule, found });

    let found = "1.0".to_owned();
    let version = MANIFEST.replace("1.0.0", "1.0");
    let version = Disk::with_base().write("base/manifest.ron", version);
    let rule = Rule::Version;
    assert_eq!(version.problem().reason, Reason::NotAllowed { rule, found });

    let cases = [
        ("players", "Pavio", Rule::PlayerId, PLAYER),
        ("teams", "Jacare", Rule::TeamId, TEAM),
        ("roles", "Mid", Rule::RoleId, ROLE),
        ("regions", "Brazil", Rule::RegionId, REGION),
        ("backgrounds", "Analyst", Rule::BackgroundId, BACKGROUND),
    ];
    for (list, found, rule, text) in cases {
        let text = format!("({list}: {{\"{found}\": {text}}})");
        let problem = Disk::with_base().write("base/more.ron", text).problem();
        let found = found.to_owned();
        assert_eq!(problem.reason, Reason::NotAllowed { rule, found });
    }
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
}

#[test]
fn each_mistake_in_a_whole_file_has_its_own_reason() {
    let reason_of = |path, text: &str| Disk::with_base().write(path, text).problem().reason;
    let team = "base/teams/jacare.ron";
    let whole_files = [
        ("(teams: {\"team:jacare", Reason::Grammar(Grammar::Quote)),
        ("(teams: {}) x", Reason::Grammar(Grammar::ExtraText)),
        (
            "(teams: {\"team:jacare\": @})",
            Reason::Grammar(Grammar::Other),
        ),
        ("(teams: [])", Reason::WrongType(ValueType::Map)),
        ("[]", Reason::WrongType(ValueType::Fields)),
    ];
    for (text, reason) in whole_files {
        assert_eq!(reason_of(team, text), reason, "{text}");
    }
    assert_eq!(
        reason_of(team, &one("team:jacare", "[]")),
        Reason::WrongType(ValueType::Fields)
    );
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
    let whole = Disk::with_base().write("base/teams/jacare.ron", one("team:jacare", "[]"));
    assert_eq!(whole.problem().field, None);
    let text = "(teams: {\"team:jacare\": @})";
    let broken = Disk::with_base().write("base/teams/jacare.ron", text);
    assert_eq!(broken.problem().field, None);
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
fn a_role_needs_a_weight() {
    let role = one("role:mid", r#"(name: "Mid", place: 3, weights: ())"#);
    let problem = Disk::with_base()
        .write("base/roles/mid.ron", role)
        .problem();
    assert_eq!(problem.reason, Reason::NoWeights);
    assert_eq!(problem.place, Some(at(1, 22)));
}

// spec: PKGE-015
#[test]
fn a_role_needs_a_name() {
    let role = one("role:roamer", "(place: 6, weights: (laning: 1))");
    let problem = Disk::with_base()
        .write("base/roles/roamer.ron", role)
        .problem();
    assert_eq!(problem.reason, Reason::MissingField("name".to_owned()));
    assert_eq!(problem.file, "base/roles/roamer.ron");
}

#[test]
fn a_package_needs_a_manifest_of_a_known_format() {
    let disk = Disk::without_manifest();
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
    let problems = Disk::new()
        .write("base/manifest.ron", newer)
        .write("base/teams/jacare.ron", "(full_name: 5)")
        .write("base/notes.txt", "Hello")
        .write("mod/manifest.ron", needs_base("1.0.0"))
        .write("mod/players/pavio.ron", one("player:pavio", PLAYER))
        .problems(&["base", "mod"]);
    assert_eq!(problems.len(), 1, "{problems:#?}");
    assert_eq!(problems[0].reason, Reason::UnknownFormat(2));
}

#[test]
fn a_broken_manifest_still_counts_for_those_that_need_it() {
    let problems = Disk::with_base()
        .write("base/manifest.ron", MANIFEST.replace("title", "titel"))
        .write("mod/manifest.ron", needs_base("1.0.0"))
        .problems(&["base", "mod"]);
    let files: Vec<&str> = problems.iter().map(|problem| &*problem.file).collect();
    assert_eq!(files, ["base/manifest.ron"]);
}

#[test]
fn a_file_from_a_windows_editor_is_read() {
    let disk = Disk::with_base().write(
        "base/teams/jacare.ron",
        format!("\u{feff}{}", one("team:jacare", TEAM)),
    );
    assert!(disk.load(&["base"]).is_ok());
}

#[test]
fn a_package_is_in_a_world_once() {
    let problems = Disk::with_base().problems(&["base", "base"]);
    let repeated = Reason::RepeatedPackage("package:base".to_owned());
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].reason, repeated);
}

fn without_start(manifest: &str) -> String {
    let line = "  start: (season: \"2027-01-04\", roster: \"2026-11-16\"),\n";
    assert!(manifest.contains(line));
    manifest.replace(line, "")
}

fn start(world: &World) -> [String; 2] {
    [world.start.season(), world.start.roster()].map(|day| day.to_string())
}

// spec: PKGE-017
#[test]
fn the_last_start_dates_count() {
    let older = MANIFEST
        .replace("base", "mod")
        .replace("2027-01-04", "2015-01-05")
        .replace("2026-11-16", "2014-11-17");
    let silent = needs_base("1.0.0").replace("package:mod", "package:silent");
    let disk = Disk::with_base()
        .write("mod/manifest.ron", older)
        .write("silent/manifest.ron", without_start(&silent));
    let world = disk.load(&["base", "silent"]).unwrap();
    assert_eq!(start(&world), ["2027-01-04", "2026-11-16"]);
    let world = disk.load(&["base", "mod", "silent"]).unwrap();
    assert_eq!(start(&world), ["2015-01-05", "2014-11-17"]);
}

// spec: PKGE-018
#[test]
fn a_world_says_when_it_starts_and_who_a_coach_can_be() {
    let missing = |reason| Problem {
        file: "base/manifest.ron".to_owned(),
        place: None,
        field: None,
        reason,
    };
    let disk = Disk::with_base()
        .write("base/manifest.ron", without_start(MANIFEST))
        .write("base/backgrounds/analyst.ron", "()");
    let expected = [Reason::NoStart, Reason::NoBackground].map(missing);
    assert_eq!(disk.problems(&["base"]), expected);
}

#[test]
fn a_broken_background_or_date_is_not_missing_too() {
    let nameless = one("background:analyst", "(about: \"Known by coaches.\")");
    let disk = Disk::with_base().write("base/backgrounds/analyst.ron", nameless);
    let missing = Reason::MissingField("name".to_owned());
    assert_eq!(disk.problem().reason, missing);

    let disk = Disk::with_base().write("base/manifest.ron", MANIFEST.replace("2027-01-04", "soon"));
    let problem = disk.problem();
    assert_eq!(problem.field, Some("start.season".to_owned()));
}

// spec: PKGE-019
#[test]
fn the_roster_date_comes_first() {
    for (roster, season) in [("2027-01-04", "2027-01-04"), ("2027-02-01", "2027-01-04")] {
        let dates = format!("(season: \"{season}\", roster: \"{roster}\")");
        let good = "(season: \"2027-01-04\", roster: \"2026-11-16\")";
        let disk = Disk::with_base().write("base/manifest.ron", MANIFEST.replace(good, &dates));
        let expected = Problem {
            file: "base/manifest.ron".to_owned(),
            place: Some(at(9, 53)),
            field: Some("start".to_owned()),
            reason: Reason::NotAllowed {
                rule: Rule::StartDates,
                found: roster.to_owned(),
            },
        };
        assert_eq!(disk.problem(), expected);
    }
}

// spec: PKGE-020
#[test]
fn a_team_is_in_a_region_that_exists() {
    let team = TEAM.replace("region:brazil", "region:nowhere");
    let disk = Disk::with_base().write("base/teams/jacare.ron", one("team:jacare", &team));
    let problem = disk.problem();
    assert_eq!(problem.field, Some("region".to_owned()));
    let missing = "region:nowhere".to_owned();
    assert_eq!(problem.reason, Reason::NoSuchThing(missing));
}

#[test]
fn a_mod_alone_only_misses_its_base() {
    let problems = Disk::new()
        .write("mod/manifest.ron", without_start(&needs_base("1.0.0")))
        .write("mod/team.ron", one("team:jacare", TEAM))
        .problems(&["mod"]);
    let reasons: Vec<Reason> = problems.into_iter().map(|found| found.reason).collect();
    let missing = "package:base".to_owned();
    assert_eq!(reasons, [Reason::MissingPackage(missing)]);
}

#[test]
fn a_background_says_what_it_is_in_one_line() {
    let long = BACKGROUND.replace("Known by coaches.", &"a".repeat(161));
    let disk = Disk::with_base().write(
        "base/backgrounds/analyst.ron",
        one("background:analyst", &long),
    );
    let problem = disk.problem();
    assert_eq!(problem.field, Some("about".to_owned()));
    let Reason::NotAllowed { rule, .. } = problem.reason else {
        panic!("{problem:?}");
    };
    assert_eq!(rule, Rule::About { most: 160 });
}

#[test]
fn a_world_without_packages_is_a_problem() {
    let problems = Folders(Vec::new()).load().unwrap_err();
    let reasons: Vec<Reason> = problems.into_iter().map(|found| found.reason).collect();
    assert_eq!(reasons, [Reason::NoStart, Reason::NoBackground]);
}

const LOGO: &str =
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><path d="M0 0h9"/></svg>"#;

fn with_logo(path: &str) -> Disk {
    let team = TEAM.replace("tag:", &format!("logo: \"{path}\", tag:"));
    Disk::with_base().write("base/teams/jacare.ron", one("team:jacare", &team))
}

// spec: PKGE-022
#[test]
fn a_team_has_the_logo_of_its_package() {
    let world = with_logo("teams/jacare.svg")
        .write("base/teams/jacare.svg", LOGO)
        .load(&["base"])
        .unwrap();
    let logo = world.logos.get(&"team:jacare".parse().unwrap());
    assert_eq!(logo.map(|logo| &*logo.0), Some(LOGO));

    let world = with_logo("teams/jacare.svg")
        .write("base/teams/jacare.svg", LOGO)
        .write("mod/manifest.ron", needs_base("1.0.0"))
        .write("mod/team.ron", one("team:jacare", TEAM))
        .load(&["base", "mod"])
        .unwrap();
    assert!(world.logos.is_empty());
}

// spec: PKGE-023
#[test]
fn a_logo_is_a_file_of_the_same_package() {
    let problem = with_logo("jacare.svg")
        .write("base/teams/jacare.svg", LOGO)
        .problem();
    assert_eq!(problem.file, "base/teams/jacare.ron");
    let missing = "jacare.svg".to_owned();
    assert_eq!(
        problem.reason,
        Reason::Picture(BadPicture::Missing(missing))
    );

    let outside = with_logo("../mod/jacare.svg")
        .write("mod/manifest.ron", needs_base("1.0.0"))
        .write("mod/jacare.svg", LOGO);
    assert_eq!(outside.problems(&["base", "mod"]).len(), 1);
}

// spec: PKGE-024
#[test]
fn a_file_that_is_not_a_picture_is_named_once() {
    let elsewhere = LOGO.replace("http://www.w3.org/2000/svg", "http://example.org");
    let trap = format!("<!DOCTYPE svg [<!ENTITY a \"b\">]>{LOGO}");
    let html = "<html xmlns=\"http://www.w3.org/2000/svg\"/>";
    for text in ["Hello", "<svg", html, &elsewhere, &trap] {
        let problem = with_logo("logo.svg").write("base/logo.svg", text).problem();
        assert_eq!(problem.file, "base/logo.svg");
        assert_eq!(
            problem.reason,
            Reason::Picture(BadPicture::Unknown),
            "{text}"
        );
    }
}

#[test]
fn a_logo_has_a_largest_size() {
    let padded = |size: usize| format!("{LOGO}{}", " ".repeat(size - LOGO.len()));
    let disk = with_logo("logo.svg").write("base/logo.svg", padded(102_400));
    assert!(disk.load(&["base"]).is_ok());
    let problem = disk.write("base/logo.svg", padded(102_401)).problem();
    assert_eq!(
        problem.reason,
        Reason::Picture(BadPicture::Heavy { most: 100 })
    );
}

#[test]
fn a_player_can_have_a_full_name() {
    let of = |disk: &Disk| {
        let content = moba(disk.load(&["base"]).unwrap());
        let player = content.players.into_values().next().unwrap();
        player.person.full_name.map(|name| name.to_string())
    };
    assert_eq!(of(&Disk::with_base()), None);

    let named = PLAYER.replace("born:", "full_name: \"Rafael Moraes\", born:");
    let disk = Disk::with_base().write("base/players/pavio.ron", one("player:pavio", &named));
    assert_eq!(of(&disk).as_deref(), Some("Rafael Moraes"));
}

fn with_picture(path: &str) -> Disk {
    let player = PLAYER.replace("born:", &format!("picture: \"{path}\", born:"));
    Disk::with_base().write("base/players/pavio.ron", one("player:pavio", &player))
}

// spec: PKGE-027
#[test]
fn a_player_has_the_picture_of_their_package() {
    use image::ImageFormat as Written;
    let files = [
        ("pavio.svg", LOGO.as_bytes().to_vec(), ImageFormat::Svg),
        (
            "pavio.png",
            pixels(512, 512, Written::Png),
            ImageFormat::Png,
        ),
        ("pavio.jpg", pixels(8, 8, Written::Jpeg), ImageFormat::Jpeg),
        ("pavio.webp", pixels(8, 8, Written::WebP), ImageFormat::WebP),
        // What is in the file counts, not its name.
        ("pavio.jpeg", pixels(8, 8, Written::Png), ImageFormat::Png),
    ];
    for (name, bytes, format) in files {
        let disk = with_picture(name).write(&format!("base/{name}"), &bytes);
        let world = disk.load(&["base"]).unwrap();
        let expected = [("player:pavio".parse().unwrap(), Image { format, bytes })];
        assert_eq!(world.pictures, expected.into(), "{name}");

        let replaced = disk
            .write("mod/manifest.ron", needs_base("1.0.0"))
            .write("mod/pavio.ron", one("player:pavio", PLAYER));
        let world = replaced.load(&["base", "mod"]).unwrap();
        assert!(world.pictures.is_empty(), "{name}");
    }
}

// spec: PKGE-025
#[test]
fn a_picture_with_the_wrong_sides_is_named() {
    let png = |width, height| {
        let bytes = pixels(width, height, image::ImageFormat::Png);
        // A flat picture is a small file, so only its sides are wrong.
        assert!(bytes.len() < 100 * 1024);
        let problem = with_picture("pavio.png")
            .write("base/pavio.png", bytes)
            .problem();
        assert_eq!(problem.file, "base/pavio.png");
        problem.reason
    };
    let large = |side| Reason::Picture(BadPicture::Large { side, most: 512 });
    assert_eq!(png(2000, 2000), large(2000));
    assert_eq!(png(513, 513), large(513));
    let (width, height) = (300, 200);
    assert_eq!(
        png(width, height),
        Reason::Picture(BadPicture::NotSquare { width, height })
    );
}

#[test]
fn a_file_with_no_pixels_is_not_a_picture() {
    let cut = pixels(8, 8, image::ImageFormat::Png)[..12].to_vec();
    let gif = b"GIF89a\x01\x00\x01\x00\x00\x00\x00;".to_vec();
    for bytes in [cut, gif, LOGO.as_bytes().to_vec(), Vec::new()] {
        let disk = with_picture("pavio.png").write("base/pavio.png", bytes);
        assert_eq!(disk.problem().reason, Reason::Picture(BadPicture::Unknown));
    }
}

#[test]
fn a_picture_of_pixels_has_a_largest_size() {
    let mut bytes = pixels(8, 8, image::ImageFormat::Png);
    bytes.resize(102_400, 0);
    let disk = with_picture("pavio.png").write("base/pavio.png", &bytes);
    assert!(disk.load(&["base"]).is_ok());
    bytes.push(0);
    let problem = disk.write("base/pavio.png", bytes).problem();
    assert_eq!(
        problem.reason,
        Reason::Picture(BadPicture::Heavy { most: 100 })
    );
}

#[test]
fn a_player_can_only_name_a_picture_that_is_there() {
    let problem = with_picture("pavio.png").problem();
    assert_eq!(problem.file, "base/players/pavio.ron");
    let missing = "pavio.png".to_owned();
    assert_eq!(
        problem.reason,
        Reason::Picture(BadPicture::Missing(missing))
    );
}

#[test]
fn a_logo_has_no_pixels() {
    let bytes = pixels(8, 8, image::ImageFormat::Png);
    let problem = with_logo("logo.png")
        .write("base/logo.png", bytes)
        .problem();
    assert_eq!(problem.file, "base/teams/jacare.ron");
    let logo = "logo.png".to_owned();
    assert_eq!(
        problem.reason,
        Reason::Picture(BadPicture::LogoNotSvg(logo))
    );
}
