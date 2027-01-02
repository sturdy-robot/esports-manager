// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::NewsArchive;
use crate::image::addresses;
use crate::{ArticleContent, BrokenSave, Pictures};

/// The pictures of the players of both teams in this article. Satire names nobody,
/// so it has none.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn article_pictures(save: &mut impl NewsArchive, number: u32) -> Result<Pictures, BrokenSave> {
    let mut all = Pictures::new();
    if let Some(ArticleContent::Match(article)) =
        save.article(number)?.map(|one| one.article.content)
    {
        for team in [&article.about.winner, &article.about.loser] {
            all.extend(addresses(&save.pictures_of(team)?));
        }
    }
    Ok(all)
}
