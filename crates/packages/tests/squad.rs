// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shows the sample package's team, as the Squad screen will.

use std::io;
use std::path::PathBuf;

use app::{Squad, World, WorldSource, squad};
use domain::Date;
use packages::Folders;

fn sample() -> io::Result<World> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/sample");
    let world = Folders(vec![folder]).load();
    world.map_err(|problems| io::Error::other(format!("{problems:#?}")))
}

/// On the day in the approved pictures.
fn jacare() -> Option<Squad> {
    let today: Date = "2027-02-10".parse().ok()?;
    squad(&sample().ok()?, &"team:jacare".parse().ok()?, today)
}

#[test]
fn a_squad_is_in_the_order_of_its_roles() {
    let squad = jacare().unwrap();
    assert_eq!(squad.team.name, "Jacaré Esports");
    let shown: Vec<(&str, &str, i16, u32)> = squad
        .players
        .iter()
        .map(|player| (&*player.nickname, &*player.role, player.age, player.ovr))
        .collect();
    let expected = [
        ("Tijolo", "role:top", 24, 78),
        ("Cipó", "role:jungle", 22, 81),
        ("Pavio", "role:mid", 20, 86),
        ("Gatilho", "role:bot", 23, 83),
        ("Abraço", "role:support", 26, 76),
    ];
    assert_eq!(shown, expected);
    assert_eq!(squad.average_age, Some(23.0));
}
