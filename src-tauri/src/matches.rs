// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The commands that move time, and show the matches and messages of the user.

use app::{Approach, BrokenSave, Inbox, MatchToday, NotMoved, OwnMatch, Pictures};
use db::Saves;
use tauri::State;

/// The next match of the user's team, if its calendar has one.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_next_match(saves: State<'_, Saves>) -> Result<Option<OwnMatch>, BrokenSave> {
    Ok(saves.ask(app::next_match)?.flatten())
}

/// Today's matches of the user's team, in order.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_matches_today(saves: State<'_, Saves>) -> Result<Vec<MatchToday>, BrokenSave> {
    Ok(saves.ask(app::matches_today)?.unwrap_or_default())
}

/// The pictures of the players that the user's team meets today, or nothing
/// outside a career.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_rival_pictures(saves: State<'_, Saves>) -> Result<Option<Pictures>, BrokenSave> {
    saves.ask(app::rival_pictures)
}

/// Moves time forward to the next thing that needs the user. `left` has the
/// numbers of the messages that the user leaves unanswered.
// Each day writes a file, and `async` keeps the window alive.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its arguments by value"
)]
pub(crate) fn go_on(saves: State<'_, Saves>, left: Vec<u32>) -> Result<(), NotMoved> {
    app::go_on(saves.inner(), &left)
}

/// The user's messages, or nothing outside a career.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_inbox(saves: State<'_, Saves>) -> Result<Option<Inbox>, BrokenSave> {
    saves.ask(app::inbox)
}

/// Answers a message. One that is over stays as it is.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn answer_message(
    saves: State<'_, Saves>,
    number: u32,
    approach: Approach,
) -> Result<(), NotMoved> {
    app::answer(saves.inner(), number, approach.into())
}

/// Plays today's match of the user's team, and the others of the day.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn play_match(saves: State<'_, Saves>) -> Result<(), NotMoved> {
    app::play_match(saves.inner())
}

#[cfg(test)]
mod tests {
    use app::{Choices, Start};
    use tauri::Manager;

    use crate::commands;
    use crate::commands::tests::{app_in, choices};

    // spec: LOOP-001
    // spec: MTCH-007
    #[test]
    fn a_new_career_reaches_its_first_match_and_plays_it() {
        let home = tempfile::tempdir().unwrap();
        let app = app_in(home.path(), "../content/base");
        assert_eq!(super::go_on(app.state(), Vec::new()), Ok(()));
        assert_eq!(super::get_next_match(app.state()), Ok(None));
        assert_eq!(super::get_matches_today(app.state()), Ok(Vec::new()));
        assert_eq!(super::get_rival_pictures(app.state()), Ok(None));
        assert_eq!(super::get_inbox(app.state()), Ok(None));
        let start = Choices {
            start: Start::Season,
            ..choices("team:maen")
        };
        commands::start_career(app.state(), app.state(), start).unwrap();
        let next = super::get_next_match(app.state()).unwrap().unwrap();
        assert_eq!(super::get_matches_today(app.state()), Ok(Vec::new()));
        let inbox = super::get_inbox(app.state()).unwrap().unwrap();
        assert!(inbox.open.is_empty() && inbox.over.is_empty());
        let nothing = super::answer_message(app.state(), 1, app::Approach::Listen);
        assert_eq!(nothing, Ok(()));

        super::go_on(app.state(), Vec::new()).unwrap();
        let career = commands::get_career(app.state()).unwrap().unwrap();
        assert_eq!(
            (career.today, career.has_match_today),
            (next.day.clone(), true)
        );
        let today = super::get_matches_today(app.state()).unwrap().remove(0);
        assert_eq!((&today.game, today.rivals.len()), (&next, 5));
        let pictures = super::get_rival_pictures(app.state()).unwrap().unwrap();
        assert!(
            today
                .rivals
                .iter()
                .all(|one| pictures.contains_key(&one.id))
        );

        super::play_match(app.state()).unwrap();
        let career = commands::get_career(app.state()).unwrap().unwrap();
        assert!(!career.has_match_today && career.league.unwrap().place.is_some());
        let over = super::get_matches_today(app.state()).unwrap().remove(0);
        assert!(over.game.score.is_some());
        let next = super::get_next_match(app.state()).unwrap().unwrap();
        assert_ne!(next.day, over.game.day);
    }

    // spec: NEWS-001
    #[test]
    fn a_player_asks_for_a_talk_and_gets_an_answer() {
        let home = tempfile::tempdir().unwrap();
        let app = app_in(home.path(), "../content/base");
        let start = Choices {
            start: Start::Season,
            ..choices("team:katapum")
        };
        commands::start_career(app.state(), app.state(), start).unwrap();
        // One of the weakest teams soon has something to talk about.
        let asked = (0..40).find_map(|_| {
            let career = commands::get_career(app.state()).unwrap().unwrap();
            if career.has_match_today {
                super::play_match(app.state()).unwrap();
            } else {
                super::go_on(app.state(), Vec::new()).unwrap();
            }
            super::get_inbox(app.state()).unwrap().unwrap().open.pop()
        });
        let number = asked.unwrap().number;
        super::answer_message(app.state(), number, app::Approach::Listen).unwrap();
        let inbox = super::get_inbox(app.state()).unwrap().unwrap();
        assert_eq!((inbox.open.len(), inbox.over.len()), (0, 1));
        let ending = inbox.over[0].ending.as_ref().unwrap();
        assert_eq!(ending.approach, Some(app::Approach::Listen));
    }
}
