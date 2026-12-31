// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Real packages go into a save and come out the same.

use app::{GenreContent, Save, squad};
use helper::save;

#[cfg(test)]
mod helper {
    use std::path::{Path, PathBuf};

    use app::{Now, World, WorldSource};
    use db::SaveFile;
    use packages::Folders;
    use tempfile::TempDir;

    pub(crate) fn save(folder: &str, team: &str) -> (TempDir, World, SaveFile) {
        let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
        let world = Folders(vec![folder]).load().unwrap();
        let now = Now {
            today: "2027-02-10".parse().unwrap(),
            team: team.parse().unwrap(),
        };
        let home = tempfile::tempdir().unwrap();
        let save = SaveFile::create(&home.path().join("a.sqlite"), &world, &now).unwrap();
        (home, world, save)
    }
}

#[test]
fn a_save_gives_back_the_base_world() {
    let (_home, world, mut save) = save("../../content/base", "team:furada");
    for (id, team) in &world.teams {
        let (kept, logo) = save.team(id).unwrap();
        assert_eq!((&kept, logo.as_ref()), (team, world.logos.get(id)));
    }
    let GenreContent::Moba(content) = world.genre;
    for (id, player) in &content.players {
        let GenreContent::Moba(kept) = save.players_of(player.team.as_ref().unwrap()).unwrap();
        assert_eq!(kept.players.get(id), Some(player));
        assert_eq!(kept.roles, content.roles);
    }
}

/// On the day in the approved pictures.
#[test]
fn a_squad_is_in_the_order_of_its_roles() {
    let (_home, _, mut save) = save("../packages/tests/sample", "team:jacare");
    let squad = squad(&mut save).unwrap();
    let shown: Vec<(&str, &str, i16, u32)> = squad
        .starters
        .iter()
        .map(|player| {
            (
                &*player.nickname,
                &*player.role.name,
                player.age,
                player.ovr,
            )
        })
        .collect();
    let expected = [
        ("Tijolo", "Top", 24, 78),
        ("Cipó", "Jungle", 22, 81),
        ("Pavio", "Mid", 20, 86),
        ("Gatilho", "Bot", 23, 83),
        ("Abraço", "Support", 26, 76),
    ];
    assert_eq!(shown, expected);
    assert_eq!(squad.substitutes, []);
    assert_eq!(squad.average_age, Some(23.0));
}
