// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The commands of the news page.

use app::{Approach, ArticleList, ArticlePage, BrokenSave, NotMoved, Pictures, Stand};
use db::Saves;
use tauri::State;

/// The newest articles in this language, such as `pt-BR`, at most this many.
/// Nothing outside a career.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its arguments by value"
)]
pub(crate) fn get_articles(
    saves: State<'_, Saves>,
    language: String,
    most: u32,
) -> Result<Option<ArticleList>, BrokenSave> {
    saves.ask(|save| app::articles(save, &language, most))
}

/// One article in this language, or nothing if the career doesn't have it.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its arguments by value"
)]
pub(crate) fn get_article(
    saves: State<'_, Saves>,
    number: u32,
    language: String,
) -> Result<Option<ArticlePage>, BrokenSave> {
    Ok(saves
        .ask(|save| app::article(save, number, &language))?
        .flatten())
}

/// The pictures of the players that an article can name. Nothing outside a career.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn get_article_pictures(
    saves: State<'_, Saves>,
    number: u32,
) -> Result<Option<Pictures>, BrokenSave> {
    saves.ask(|save| app::article_pictures(save, number))
}

/// Talks to the user's player whom a rival provoked in this article. It counts once.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn talk_about_article(
    saves: State<'_, Saves>,
    number: u32,
    approach: Approach,
) -> Result<(), NotMoved> {
    app::talk_about(saves.inner(), number, approach.into())
}

/// Tells the user's player who provoked a rival in this article what the user thinks
/// of it. It counts once.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri passes its state by value"
)]
pub(crate) fn stand_by_player(
    saves: State<'_, Saves>,
    number: u32,
    stand: Stand,
) -> Result<(), NotMoved> {
    app::stand_by(saves.inner(), number, stand.into())
}

#[cfg(test)]
mod tests {
    use app::{Approach, ArticleAside, ArticleList, Stand};
    use db::{Saves, Stamp};
    use tauri::Manager;

    use crate::commands::tests::{app_in, choices};
    use crate::new_game::BaseWorld;
    use crate::{commands, matches};

    // spec: NEWS-011
    #[test]
    fn the_first_match_of_a_career_is_in_the_news() {
        let home = tempfile::tempdir().unwrap();
        let app = app_in(home.path(), "../content/base");
        let newest = || super::get_articles(app.state(), "en".to_owned(), 9);
        assert_eq!(newest(), Ok(None));
        let one = |number| super::get_article(app.state(), number, "en".to_owned());
        assert_eq!(one(1), Ok(None));
        let pictures = |number| super::get_article_pictures(app.state(), number);
        assert_eq!(pictures(1), Ok(None));
        let choices = app::Choices {
            start: app::Start::Season,
            ..choices("team:maen")
        };
        commands::start_career(app.state(), app.state(), choices).unwrap();
        let empty = ArticleList {
            articles: Vec::new(),
            has_more: false,
        };
        assert_eq!(newest(), Ok(Some(empty)));
        matches::go_on(app.state(), Vec::new()).unwrap();
        matches::play_match(app.state()).unwrap();
        let list = newest().unwrap().unwrap();
        let results: Vec<_> = list
            .articles
            .iter()
            .filter_map(|card| card.result.as_ref().map(|result| (card, result)))
            .filter(|(_, result)| {
                let teams = [&result.first.team.id, &result.second.team.id];
                teams.iter().any(|id| **id == "team:maen")
            })
            .collect();
        let [(card, _)] = &results[..] else {
            panic!("{list:?}");
        };
        let page = one(card.number).unwrap().unwrap();
        assert_eq!(page.card.headline, card.headline);
        assert!(card.drawing.is_some() && card.portal.logo.is_some());
        assert_eq!(one(9999), Ok(None));
        // Both teams' starters can be in it, and each of them has a picture.
        let pictures = pictures(card.number).unwrap().unwrap();
        assert!(pictures.len() >= 10, "{:?}", pictures.keys());
    }

    // spec: PRES-013
    // spec: PRES-018
    #[test]
    fn the_coach_reacts_to_trash_talk() {
        let home = tempfile::tempdir().unwrap();
        let app = tauri::test::mock_app();
        app.manage(BaseWorld::at("../content/base"));
        // Always the same career, in which both happen in the first days.
        let stamp = || {
            Ok(Stamp {
                career: 1,
                seed: 16,
                made: 0,
            })
        };
        app.manage(Saves::resume(home.path().to_owned(), stamp));
        let choices = app::Choices {
            start: app::Start::Season,
            ..choices("team:maen")
        };
        commands::start_career(app.state(), app.state(), choices).unwrap();
        let aside = |number| {
            let page = super::get_article(app.state(), number, "en".to_owned());
            page.unwrap().unwrap().aside
        };
        matches::go_on(app.state(), Vec::new()).unwrap();
        let list = super::get_articles(app.state(), "en".to_owned(), 30);
        let (mut target, mut talker) = (None, None);
        for card in list.unwrap().unwrap().articles {
            match aside(card.number) {
                Some(ArticleAside::Target(_)) => target = Some(card.number),
                Some(ArticleAside::Talker(_)) => talker = Some(card.number),
                None => {}
            }
        }
        let (Some(target), Some(talker)) = (target, talker) else {
            panic!("the career with this seed has changed, so try others: {target:?} {talker:?}");
        };

        super::talk_about_article(app.state(), target, Approach::Listen).unwrap();
        let after = format!("{:?}", aside(target));
        assert!(after.contains("approach: Listen"), "{after}");
        let inbox = matches::get_inbox(app.state()).unwrap().unwrap();
        assert_eq!((inbox.open.len(), inbox.over.len()), (0, 1));
        super::stand_by_player(app.state(), talker, Stand::ToneDown).unwrap();
        let after = format!("{:?}", aside(talker));
        assert!(after.contains("stand: Some(ToneDown)"), "{after}");
    }
}
