// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Writes and reads the articles of a career.

use std::collections::BTreeMap;

use app::{
    Article, ArticleContent, KeptArticle, MatchArticle, TauntArticle, UsedExcerpt, UsedStoryline,
};
use diesel::dsl::max;
use diesel::prelude::*;
use domain::{PortalId, StorylineId, TeamId, Told};

use crate::article_rows::{ArticleRow, SaidRow, ToldRow, UsedRow, ValueRow, count};
use crate::rows::{bad, id};
use crate::schema::{
    article_excerpts, article_quotes, article_storylines, article_values, articles,
};
use crate::tournament_rows::date;
use crate::{SaveError, taunts};

pub(crate) fn add(connection: &mut SqliteConnection, article: &Article) -> Result<(), SaveError> {
    let number = last_number(connection)? + 1;
    let taunt = match &article.content {
        ArticleContent::Taunt(article) => Some(taunts::add(connection, &article.about)?),
        ArticleContent::Satire(_) | ArticleContent::Match(_) => None,
    };
    diesel::insert_into(articles::table)
        .values(ArticleRow::new(number, article, taunt))
        .execute(connection)?;
    let (excerpts, storylines) = match &article.content {
        ArticleContent::Satire(_) => return Ok(()),
        ArticleContent::Taunt(article) => (&article.excerpts, &[][..]),
        ArticleContent::Match(article) => (&article.excerpts, &article.storylines[..]),
    };
    for (place, told) in (1..).zip(storylines) {
        diesel::insert_into(article_storylines::table)
            .values(ToldRow::new(number, place, told))
            .execute(connection)?;
    }
    for (place, used) in (1..).zip(excerpts) {
        add_excerpt(connection, (number, place), used)?;
    }
    Ok(())
}

fn add_excerpt(
    connection: &mut SqliteConnection,
    (number, place): (i32, i32),
    used: &UsedExcerpt,
) -> Result<(), SaveError> {
    diesel::insert_into(article_excerpts::table)
        .values(UsedRow::new(number, place, used))
        .execute(connection)?;
    if let Some(said) = &used.said {
        diesel::insert_into(article_quotes::table)
            .values(SaidRow::new(number, place, said))
            .execute(connection)?;
    }
    for (gap, value) in &used.values {
        diesel::insert_into(article_values::table)
            .values(ValueRow::new(number, place, gap, value))
            .execute(connection)?;
    }
    Ok(())
}

pub(crate) fn last_number(connection: &mut SqliteConnection) -> Result<i32, SaveError> {
    let last: Option<i32> = articles::table
        .select(max(articles::number))
        .first(connection)?;
    Ok(last.unwrap_or(0))
}

/// The last article that had each excerpt.
pub(crate) fn last_excerpts(
    connection: &mut SqliteConnection,
) -> Result<BTreeMap<String, u32>, SaveError> {
    let used: Vec<(String, Option<i32>)> = article_excerpts::table
        .group_by(article_excerpts::excerpt)
        .select((article_excerpts::excerpt, max(article_excerpts::article)))
        .load(connection)?;
    last_uses(used)
}

/// The last article that had each quote.
pub(crate) fn last_quotes(
    connection: &mut SqliteConnection,
) -> Result<BTreeMap<String, u32>, SaveError> {
    let used: Vec<(String, Option<i32>)> = article_quotes::table
        .group_by(article_quotes::quote)
        .select((article_quotes::quote, max(article_quotes::article)))
        .load(connection)?;
    last_uses(used)
}

/// The last article that had each satirical story.
pub(crate) fn last_stories(
    connection: &mut SqliteConnection,
) -> Result<BTreeMap<String, u32>, SaveError> {
    let used: Vec<(Option<String>, Option<i32>)> = articles::table
        .group_by(articles::story)
        .select((articles::story, max(articles::number)))
        .load(connection)?;
    last_uses(used.into_iter().filter_map(|(id, last)| Some((id?, last))))
}

/// The last article that had each drawing.
pub(crate) fn last_scenes(
    connection: &mut SqliteConnection,
) -> Result<BTreeMap<String, u32>, SaveError> {
    let used: Vec<(Option<String>, Option<i32>)> = articles::table
        .group_by(articles::scene)
        .select((articles::scene, max(articles::number)))
        .load(connection)?;
    last_uses(used.into_iter().filter_map(|(id, last)| Some((id?, last))))
}

fn last_uses(
    used: impl IntoIterator<Item = (String, Option<i32>)>,
) -> Result<BTreeMap<String, u32>, SaveError> {
    used.into_iter()
        .filter_map(|(of, last)| last.map(|last| (of, last)))
        .map(|(of, last)| {
            let last = count(last, "number", &of)?;
            Ok((of, last))
        })
        .collect()
}

/// When the news last told each storyline about each team.
pub(crate) fn told(
    connection: &mut SqliteConnection,
) -> Result<BTreeMap<(StorylineId, TeamId), Told>, SaveError> {
    let rows: Vec<ToldRow> = article_storylines::table
        .order(article_storylines::article)
        .select(ToldRow::as_select())
        .load(connection)?;
    let mut all = BTreeMap::new();
    for row in rows {
        let of = format!("article {}", row.article);
        let UsedStoryline { id, team, run } = row.read()?;
        let run = run.map(|run| usize::try_from(run).map_err(|_| bad(&run, "run", &of)));
        let told = Told {
            article: count(row.article, "number", &of)?,
            run: run.transpose()?,
        };
        // A later article comes later.
        all.insert((id, team), told);
    }
    Ok(all)
}

pub(crate) fn newest(
    connection: &mut SqliteConnection,
    portal: Option<&PortalId>,
    most: u32,
) -> Result<Vec<KeptArticle>, SaveError> {
    let mut newest = articles::table
        .order(articles::number.desc())
        .limit(most.into())
        .select(ArticleRow::as_select())
        .into_boxed();
    if let Some(portal) = portal {
        newest = newest.filter(articles::portal.eq(portal.to_string()));
    }
    let rows: Vec<ArticleRow> = newest.load(connection)?;
    rows.iter().map(|row| read(connection, row)).collect()
}

pub(crate) fn one(
    connection: &mut SqliteConnection,
    number: u32,
) -> Result<Option<KeptArticle>, SaveError> {
    // A higher number isn't in any save.
    let Ok(number) = i32::try_from(number) else {
        return Ok(None);
    };
    let row: Option<ArticleRow> = articles::table
        .find(number)
        .select(ArticleRow::as_select())
        .first(connection)
        .optional()?;
    row.map(|row| read(connection, &row)).transpose()
}

fn read(connection: &mut SqliteConnection, row: &ArticleRow) -> Result<KeptArticle, SaveError> {
    let of = format!("article {}", row.number);
    let content = if let Some(about) = row.about(&of)? {
        let told: Vec<ToldRow> = article_storylines::table
            .filter(article_storylines::article.eq(row.number))
            .order(article_storylines::place)
            .select(ToldRow::as_select())
            .load(connection)?;
        ArticleContent::Match(MatchArticle {
            about,
            excerpts: excerpts_of(connection, row.number, &of)?,
            storylines: told.iter().map(ToldRow::read).collect::<Result<_, _>>()?,
        })
    } else if let Some(taunt) = row.taunt {
        ArticleContent::Taunt(TauntArticle {
            about: taunts::one(connection, taunt, &of)?,
            excerpts: excerpts_of(connection, row.number, &of)?,
        })
    } else {
        let story = row.story.as_deref().unwrap_or_default();
        ArticleContent::Satire(id(story, "story", &of)?)
    };
    let scene = row.scene.as_ref();
    Ok(KeptArticle {
        number: count(row.number, "number", &of)?,
        article: Article {
            day: date(&row.day, &of)?,
            portal: id(&row.portal, "portal", &of)?,
            scene: scene.map(|scene| id(scene, "scene", &of)).transpose()?,
            content,
        },
    })
}

/// The pieces of an article, in order.
fn excerpts_of(
    connection: &mut SqliteConnection,
    article: i32,
    of: &str,
) -> Result<Vec<UsedExcerpt>, SaveError> {
    let used: Vec<UsedRow> = article_excerpts::table
        .filter(article_excerpts::article.eq(article))
        .order(article_excerpts::place)
        .select(UsedRow::as_select())
        .load(connection)?;
    let values: Vec<ValueRow> = article_values::table
        .filter(article_values::article.eq(article))
        .select(ValueRow::as_select())
        .load(connection)?;
    let said: Vec<SaidRow> = article_quotes::table
        .filter(article_quotes::article.eq(article))
        .select(SaidRow::as_select())
        .load(connection)?;
    let excerpts = used.iter().map(|used| used.read((&values, &said), of));
    excerpts.collect()
}
