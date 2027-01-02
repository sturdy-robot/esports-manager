// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks the world that comes with the game.

use std::{collections::BTreeSet, path::PathBuf};

use app::{GenreContent, Key, News, NewsFact, Svg, WorldSource};
use domain::{NewsKind, Place, Play, Subject};
use packages::Folders;

const ROLES: [&str; 5] = ["top", "jungle", "mid", "bot", "support"];

#[test]
fn every_team_of_the_base_world_can_play_and_has_a_logo() {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
    let world = Folders(vec![base]).load().unwrap();
    assert_eq!((world.teams.len(), world.backgrounds.len()), (8, 7));
    let GenreContent::Moba(content) = &world.genre;
    for team in world.teams.keys() {
        let starters = content.best_line_up(team).starters;
        let roles: Vec<String> = starters
            .iter()
            .map(|starter| starter.player.role.to_string())
            .collect();
        assert!(world.logos.contains_key(team), "{team} has no logo");
        assert_eq!(roles, ROLES.map(|role| format!("role:{role}")), "{team}");
    }
}

#[test]
fn the_base_world_has_its_first_league() {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
    let world = Folders(vec![base]).load().unwrap();
    let id = "tournament:cbloko".parse().unwrap();
    let league = &world.tournaments[&id];
    assert!(world.tournament_logos.contains_key(&id));
    assert_eq!(league.teams.as_slice().len(), 8);
    // The last day of each regular season, from the real calendar of 2026.
    let ends = ["cup", "split_1", "split_2"].map(|split| {
        let split = league.splits.get(&Key::new(split).unwrap()).unwrap();
        let (_, regular) = split.stages.all().iter().next().unwrap();
        let Play::RoundRobin(regular) = &regular.play else {
            panic!("{regular:?}");
        };
        let last = regular.match_days(8).pop().unwrap();
        last.date.to_string()
    });
    assert_eq!(ends, ["2027-02-06", "2027-05-09", "2027-09-05"]);
}

#[test]
fn the_base_world_can_picture_every_kind_of_news() {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
    let world = Folders(vec![base]).load().unwrap();
    assert!(world.teams.values().all(|team| team.colour.is_some()));
    let teams = world.teams.values().map(|team| &team.genders);
    let tournaments = world.tournaments.values().map(|one| &one.genders);
    for genders in teams.chain(tournaments) {
        assert!(genders.iter().any(|(code, _)| code.to_string() == "pt-BR"));
    }
    let News {
        portals,
        portal_logos,
        scenes,
        storylines,
        excerpts,
        quotes,
        stories,
    } = world.news;
    assert_eq!((portals.len(), portal_logos.len()), (5, 5));
    for kind in NewsKind::ALL {
        let scenes = scenes.values().map(|(scene, _)| scene);
        let any = scenes.filter(|scene| scene.kind == kind && scene.when.is_empty());
        // One alone would look the same every time.
        assert!(any.count() > 1, "{kind:?}");
    }
    for (id, (_, Svg(drawing))) in &scenes {
        for colour in ["var(--a)", "var(--b)"] {
            assert!(drawing.contains(colour), "{id} has no {colour}");
        }
    }
    for story in stories.values() {
        let languages: Vec<String> = story
            .texts
            .iter()
            .map(|(code, _)| code.to_string())
            .collect();
        assert_eq!(languages, ["en", "pt-BR"]);
    }
    assert!(stories.len() > 1);
    let spec = include_str!("../../../docs/specs/storylines.md");
    let (_, table) = spec
        .split_once("### The storylines of the base world")
        .unwrap();
    let (table, _) = table.split_once("###").unwrap();
    let rows = table.lines().filter(|line| line.contains('`'));
    assert_eq!(storylines.len(), rows.count());
    for (id, excerpt) in &excerpts {
        let texts = excerpt.texts.iter().map(|(code, _)| code.to_string());
        assert_eq!(texts.collect::<Vec<_>>(), ["en", "pt-BR"], "{id}");
    }
    for (id, quote) in &quotes {
        let texts = quote.texts.iter().map(|(code, _)| code.to_string());
        assert_eq!(texts.collect::<Vec<_>>(), ["en", "pt-BR"], "{id}");
    }
}

/// What can't happen before there are other leagues, other seasons and substitutes.
const NOT_YET: [&str; 12] = [
    // It has words, and waits for a table that knows which places are safe.
    "last_moment",
    "lost_abroad",
    "weaker_region",
    "rookie",
    "old_team",
    "veteran",
    "substitute",
    "champion_out",
    "first_title",
    "title_again",
    "second_again",
    "record_game",
];

#[test]
fn every_portal_with_results_can_write_about_every_storyline() {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
    let news = Folders(vec![base]).load().unwrap().news;
    let rules = || news.excerpts.values().map(|excerpt| &excerpt.rule);
    let results = rules().filter(|rule| !rule.place.is_trash_talk());
    let portals: BTreeSet<_> = results.map(|rule| &rule.portal).collect();
    assert_eq!(portals.len(), 2);
    for portal in portals {
        let own = || rules().filter(|rule| &rule.portal == portal);
        for place in Place::NEEDED {
            let plain = own().filter(|rule| rule.place == place && rule.is_for_any());
            // The same words would come back every few days.
            assert!(plain.count() > 2, "{portal} {place:?}");
        }
        for id in news.storylines.keys() {
            let told = own().filter(|rule| rule.subject == Subject::Storyline(id.clone()));
            let name = id.to_string().replace("storyline:", "");
            let is_possible = !NOT_YET.contains(&name.as_str());
            assert!(!is_possible || told.count() > 2, "{portal} {id}");
        }
    }
}

// spec: PRES-010
#[test]
fn every_portal_with_trash_talk_can_write_about_every_rivalry() {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
    let news = Folders(vec![base]).load().unwrap().news;
    let excerpts = || news.excerpts.values();
    let about = excerpts().filter(|one| one.rule.place.is_trash_talk());
    let portals: BTreeSet<_> = about.map(|one| &one.rule.portal).collect();
    assert_eq!(portals.len(), 2);
    let is_about = |subject: &Subject<NewsFact>, name: &str| match subject {
        Subject::Facts(facts) => facts.iter().any(|fact| fact.name() == name),
        Subject::Any | Subject::Storyline(_) => false,
    };
    for portal in portals {
        let count = |place: Place, name: &str| {
            let own = excerpts().filter(|one| one.rule.portal == *portal);
            let own = own.filter(|one| one.rule.place == place);
            own.filter(|one| is_about(&one.rule.subject, name)).count()
        };
        for place in [Place::TauntTitle, Place::TauntSummary, Place::TalkerSays] {
            for name in ["AboutPlayer", "AboutTeam"] {
                assert!(count(place, name) > 2, "{portal} {place:?} {name}");
            }
        }
        let records = [
            "TalkerWonLast",
            "TalkerLostLast",
            "TalkerWon",
            "TalkerWonFinals",
        ];
        for name in records {
            assert!(count(Place::Record, name) > 2, "{portal} {name}");
        }
        assert!(count(Place::Opening, "BeforeFinal") > 2, "{portal}");
        assert!(count(Place::Opening, "JustWonTitle") > 2, "{portal}");
        for place in Place::ALL.into_iter().filter(|place| place.is_trash_talk()) {
            assert!(count(place, "JustWon") > 2, "{portal} {place:?}");
        }
    }
}
