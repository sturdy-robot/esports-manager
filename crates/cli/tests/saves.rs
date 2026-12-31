// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Real packages go into a save and come out the same.

use app::{GenreContent, Save, squad};
use helper::save;

#[cfg(test)]
mod helper {
    use std::path::{Path, PathBuf};

    use app::{Choices, Start, World, WorldSource, offer, start};
    use db::{Saves, Stamp};
    use packages::Folders;
    use tempfile::TempDir;

    /// Starts a career the way New Game does.
    pub(crate) fn save(folder: &str, team: &str) -> (TempDir, World, Saves) {
        let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
        let world = Folders(vec![folder]).load().unwrap();
        let offer = offer(&world);
        let choices = Choices {
            name: "Rafa Moraes".to_owned(),
            pronouns: app::Pronouns::She,
            country: "BR".to_owned(),
            picture: app::ChosenPicture::Drawn(offer.pictures.first().unwrap().clone()),
            background: offer.backgrounds.first().unwrap().id.clone(),
            team: team.to_owned(),
            start: Start::Season,
        };
        let home = tempfile::tempdir().unwrap();
        let stamp = || {
            Ok(Stamp {
                career: 1,
                seed: 2,
                made: 3,
            })
        };
        let saves = Saves::resume(home.path().to_owned(), stamp);
        start(&world, &choices, &saves).unwrap();
        (home, world, saves)
    }
}

#[test]
fn a_save_gives_back_the_base_world() {
    let (_home, world, saves) = save("../../content/base", "team:furada");
    for (id, team) in &world.teams {
        let (kept, logo) = saves.ask(|save| save.team(id)).unwrap().unwrap();
        assert_eq!((&kept, logo.as_ref()), (team, world.logos.get(id)));
    }
    let GenreContent::Moba(content) = world.genre;
    for (id, player) in &content.players {
        let GenreContent::Moba(kept) = saves
            .ask(|save| save.players_of(player.team.as_ref().unwrap()))
            .unwrap()
            .unwrap();
        assert_eq!(kept.players.get(id), Some(player));
        assert_eq!(kept.roles, content.roles);
    }
}

#[test]
fn a_squad_is_in_the_order_of_its_roles() {
    let (_home, _, saves) = save("../packages/tests/sample", "team:jacare");
    let squad = saves.ask(squad).unwrap().unwrap();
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
