// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks the world that comes with the game.

use std::path::PathBuf;

use app::{GenreContent, WorldSource};
use packages::Folders;

const ROLES: [&str; 5] = ["top", "jungle", "mid", "bot", "support"];

#[test]
fn every_team_of_the_base_world_can_play_and_has_a_logo() {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
    let world = Folders(vec![base]).load().unwrap();
    assert_eq!((world.teams.len(), world.backgrounds.len()), (8, 3));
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
