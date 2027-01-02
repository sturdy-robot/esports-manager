// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The commands of the page of a player.

use app::{BrokenSave, Pictures, PlayerPage};
use db::Saves;
use tauri::State;

/// One player, or nothing if the career has none with this id.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its arguments by value"
)]
pub(crate) fn get_player(
    saves: State<'_, Saves>,
    id: String,
) -> Result<Option<PlayerPage>, BrokenSave> {
    Ok(saves.ask(|save| app::player_page(save, &id))?.flatten())
}

/// The pictures of a player and their teammates, or nothing outside a career.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its arguments by value"
)]
pub(crate) fn get_player_pictures(
    saves: State<'_, Saves>,
    id: String,
) -> Result<Option<Pictures>, BrokenSave> {
    saves.ask(|save| app::player_pictures(save, &id))
}

#[cfg(test)]
mod tests {
    use app::{Choices, Rating, Start};
    use tauri::Manager;

    use crate::commands::tests::{app_in, choices};
    use crate::{commands, matches};

    #[test]
    fn a_career_has_a_page_for_each_player() {
        let home = tempfile::tempdir().unwrap();
        let app = app_in(home.path(), "../content/base");
        let page = |id: &str| super::get_player(app.state(), id.to_owned()).unwrap();
        let pictures = |id: &str| super::get_player_pictures(app.state(), id.to_owned()).unwrap();
        assert_eq!(
            (page("player:nobody"), pictures("player:nobody")),
            (None, None)
        );
        let start = Choices {
            start: Start::Season,
            ..choices("team:maen")
        };
        commands::start_career(app.state(), app.state(), start).unwrap();
        matches::go_on(app.state(), Vec::new()).unwrap();
        let rivals = matches::get_matches_today(app.state())
            .unwrap()
            .remove(0)
            .rivals;
        matches::play_match(app.state()).unwrap();

        let squad = commands::get_squad(app.state()).unwrap().unwrap();
        let (ours, theirs) = (&squad.starters[1], &rivals[0]);
        let own = page(&ours.id).unwrap();
        assert_eq!(
            (&own.nickname, own.ovr),
            (&ours.nickname, Rating::Exact(ours.ovr))
        );
        assert!(own.full_name.is_some() && own.own.is_some());
        assert_eq!((own.matches.len(), own.totals.played), (1, 1));
        assert!(own.before.is_some() && own.after.is_some());

        let rival = page(&theirs.id).unwrap();
        assert_eq!(rival.ovr, Rating::Range(theirs.ovr));
        assert!(rival.own.is_none() && rival.form.is_some());
        assert!(pictures(&theirs.id).unwrap().contains_key(&theirs.id));
        assert!(page("player:nobody").is_none());
    }
}
