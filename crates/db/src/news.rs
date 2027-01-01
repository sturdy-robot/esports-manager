// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The portals, scenes and stories of a career, and what the portals wrote.

use std::collections::BTreeMap;

use app::{Article, BrokenSave, KeptArticle, News, NewsArchive, NewsChoices, Svg};
use diesel::dsl::max;
use diesel::prelude::*;
use domain::{Keyed, Locale, Name, PortalId, SceneId, Story, StoryId};

use crate::news_rows::{ArticleRow, StoryRow, TextRow, count, scene, scene_texts};
use crate::rows::{bad, id, name};
use crate::schema::{articles, portals, scenes, stories, story_paragraphs, story_texts};
use crate::{SaveError, SaveFile};

/// Copies what the news of a world is made of.
pub(crate) fn begin(connection: &mut SqliteConnection, news: &News) -> Result<(), SaveError> {
    let News {
        portals: all,
        portal_logos,
        scenes: drawings,
        stories: told,
    } = news;
    for (id, portal) in all {
        let logo = portal_logos.get(id).map(|Svg(text)| text);
        diesel::insert_into(portals::table)
            .values((
                portals::id.eq(id.to_string()),
                portals::name.eq(portal.name.to_string()),
                // Each story already has a portal that writes its kind of news.
                portals::logo.eq(logo),
            ))
            .execute(connection)?;
    }
    for (id, (scene, Svg(drawing))) in drawings {
        let (kind, event) = scene_texts(*scene);
        diesel::insert_into(scenes::table)
            .values((
                scenes::id.eq(id.to_string()),
                scenes::kind.eq(kind),
                scenes::event.eq(event),
                scenes::drawing.eq(drawing),
            ))
            .execute(connection)?;
    }
    for (id, one) in told {
        story(connection, id, one)?;
    }
    Ok(())
}

fn story(connection: &mut SqliteConnection, id: &StoryId, story: &Story) -> Result<(), SaveError> {
    diesel::insert_into(stories::table)
        .values(StoryRow::new(id, story))
        .execute(connection)?;
    for (place, (language, text)) in (1..).zip(story.texts.iter()) {
        diesel::insert_into(story_texts::table)
            .values(TextRow::new(id, place, language.to_string(), text))
            .execute(connection)?;
        for (paragraph, words) in (1..).zip(&text.body) {
            diesel::insert_into(story_paragraphs::table)
                .values((
                    story_paragraphs::story.eq(id.to_string()),
                    story_paragraphs::text.eq(place),
                    story_paragraphs::place.eq::<i32>(paragraph),
                    story_paragraphs::words.eq(words.to_string()),
                ))
                .execute(connection)?;
        }
    }
    Ok(())
}

/// Adds an article after all the others.
pub(crate) fn add(connection: &mut SqliteConnection, article: &Article) -> Result<(), SaveError> {
    let last = last_number(connection)?;
    diesel::insert_into(articles::table)
        .values(ArticleRow::new(last + 1, article))
        .execute(connection)?;
    Ok(())
}

fn last_number(connection: &mut SqliteConnection) -> Result<i32, SaveError> {
    let last: Option<i32> = articles::table
        .select(max(articles::number))
        .first(connection)?;
    Ok(last.unwrap_or(0))
}

/// What the portals can choose from, without its words and drawings.
pub(crate) fn choices(connection: &mut SqliteConnection) -> Result<NewsChoices, SaveError> {
    let used: Vec<(String, Option<i32>)> = articles::table
        .group_by(articles::story)
        .select((articles::story, max(articles::number)))
        .load(connection)?;
    let last_use = last_uses(used)?;
    let rows: Vec<StoryRow> = stories::table
        .select(StoryRow::as_select())
        .load(connection)?;
    let told = rows
        .iter()
        .map(|row| {
            let used = last_use.get(&row.id).copied();
            Ok((id(&row.id, "id", &row.id)?, (row.when()?, used)))
        })
        .collect::<Result<_, SaveError>>()?;

    let used: Vec<(Option<String>, Option<i32>)> = articles::table
        .group_by(articles::scene)
        .select((articles::scene, max(articles::number)))
        .load(connection)?;
    let shown = used.into_iter().filter_map(|(id, last)| Some((id?, last)));
    let last_use = last_uses(shown)?;
    let rows: Vec<(String, Option<String>, Option<String>)> = scenes::table
        .select((scenes::id, scenes::kind, scenes::event))
        .load(connection)?;
    let drawn = rows
        .iter()
        .map(|(of, kind, event)| {
            let scene = scene(kind.as_deref(), event.as_deref(), of)?;
            Ok((id(of, "id", of)?, (scene, last_use.get(of).copied())))
        })
        .collect::<Result<_, SaveError>>()?;
    Ok(NewsChoices {
        stories: told,
        scenes: drawn,
        last_article: count(last_number(connection)?, "number", "the last article")?,
    })
}

/// The last article of each thing, by the thing's id.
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

fn read_articles(
    connection: &mut SqliteConnection,
    portal: Option<&PortalId>,
    most: u32,
) -> Result<Vec<KeptArticle>, SaveError> {
    let mut newest = articles::table
        .inner_join(stories::table)
        .order(articles::number.desc())
        .limit(most.into())
        .select(ArticleRow::as_select())
        .into_boxed();
    if let Some(portal) = portal {
        newest = newest.filter(stories::portal.eq(portal.to_string()));
    }
    let rows: Vec<ArticleRow> = newest.load(connection)?;
    rows.iter().map(ArticleRow::read).collect()
}

fn read_article(
    connection: &mut SqliteConnection,
    number: u32,
) -> Result<Option<KeptArticle>, SaveError> {
    // A higher number isn't in any save.
    let Ok(number) = i32::try_from(number) else {
        return Ok(None);
    };
    let row = articles::table
        .find(number)
        .select(ArticleRow::as_select())
        .first(connection)
        .optional()?;
    row.as_ref().map(ArticleRow::read).transpose()
}

fn read_story(connection: &mut SqliteConnection, of: &StoryId) -> Result<Story, SaveError> {
    let of = of.to_string();
    let row: StoryRow = stories::table
        .find(&of)
        .select(StoryRow::as_select())
        .first(connection)?;
    let when = row.when()?;
    let rows: Vec<TextRow> = story_texts::table
        .filter(story_texts::story.eq(&of))
        .order(story_texts::place)
        .select(TextRow::as_select())
        .load(connection)?;
    let paragraphs: Vec<(i32, String)> = story_paragraphs::table
        .filter(story_paragraphs::story.eq(&of))
        .order((story_paragraphs::text, story_paragraphs::place))
        .select((story_paragraphs::text, story_paragraphs::words))
        .load(connection)?;
    let texts = rows
        .iter()
        .map(|text| {
            let own = paragraphs.iter().filter(|(place, _)| *place == text.place);
            let body: Vec<String> = own.map(|(_, words)| words.clone()).collect();
            let language = Locale::new(&text.language);
            let language = language.ok_or_else(|| bad(&text.language, "language", &of))?;
            Ok((language, text.read(&body, when)?))
        })
        .collect::<Result<Vec<_>, SaveError>>()?;
    Ok(Story {
        portal: id(&row.portal, "portal", &of)?,
        when,
        texts: Keyed::new(texts).map_err(|_| bad(&of, "story", &of))?,
    })
}

fn read_portal(
    connection: &mut SqliteConnection,
    id: &PortalId,
) -> Result<(Name, Option<Svg>), SaveError> {
    let of = id.to_string();
    let (text, logo): (String, Option<String>) = portals::table
        .find(&of)
        .select((portals::name, portals::logo))
        .first(connection)?;
    Ok((name(&text, &of)?, logo.map(Svg)))
}

fn read_drawing(connection: &mut SqliteConnection, id: &SceneId) -> Result<Svg, SaveError> {
    let drawing: String = scenes::table
        .find(id.to_string())
        .select(scenes::drawing)
        .first(connection)?;
    Ok(Svg(drawing))
}

impl NewsArchive for SaveFile {
    fn articles(
        &mut self,
        portal: Option<&PortalId>,
        most: u32,
    ) -> Result<Vec<KeptArticle>, BrokenSave> {
        Ok(read_articles(&mut self.connection, portal, most)?)
    }

    fn article(&mut self, number: u32) -> Result<Option<KeptArticle>, BrokenSave> {
        Ok(read_article(&mut self.connection, number)?)
    }

    fn story(&mut self, id: &StoryId) -> Result<Story, BrokenSave> {
        Ok(read_story(&mut self.connection, id)?)
    }

    fn portal(&mut self, id: &PortalId) -> Result<(Name, Option<Svg>), BrokenSave> {
        Ok(read_portal(&mut self.connection, id)?)
    }

    fn drawing(&mut self, id: &SceneId) -> Result<Svg, BrokenSave> {
        Ok(read_drawing(&mut self.connection, id)?)
    }
}
