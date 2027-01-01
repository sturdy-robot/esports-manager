// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The commands of the news page.

use app::{ArticleList, ArticlePage, BrokenSave};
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

#[cfg(test)]
mod tests {
    use app::ArticleList;
    use tauri::Manager;

    use crate::commands::tests::{app_in, choices};
    use crate::{commands, matches};

    #[test]
    fn a_new_career_has_no_news() {
        let home = tempfile::tempdir().unwrap();
        let app = app_in(home.path(), "../content/base");
        let newest = || super::get_articles(app.state(), "en".to_owned(), 9);
        assert_eq!(newest(), Ok(None));
        let one = |number| super::get_article(app.state(), number, "en".to_owned());
        assert_eq!(one(1), Ok(None));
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
        assert_eq!(one(9999), Ok(None));
    }
}
