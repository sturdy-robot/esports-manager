// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks the world that comes with the game.

use std::path::PathBuf;

use app::{GenreContent, Key, News, Svg, WorldSource};
use domain::{MatchEvent, NewsKind, Occasion, Play, Scene};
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
        stories,
    } = world.news;
    assert_eq!((portals.len(), portal_logos.len()), (5, 5));
    for kind in NewsKind::ALL {
        let any = |(scene, _): &&(Scene, Svg)| *scene == Scene::Of(kind);
        // One alone would look the same every time.
        assert!(scenes.values().filter(any).count() > 1, "{kind:?}");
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
    let fitting = |when| stories.values().filter(|story| story.when == when).count();
    for event in MatchEvent::ALL {
        let is_harsh = false;
        assert!(
            fitting(Occasion::Match { event, is_harsh }) > 1,
            "{event:?}"
        );
    }
    assert!(fitting(Occasion::Anytime) > 1);
}
