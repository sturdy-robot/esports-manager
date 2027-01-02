// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the news is made of.

use std::collections::{BTreeMap, BTreeSet};

use app::{BrokenSave, KeptArticle, News, NewsArchive, NewsChoices, NewsFact, Svg};
use diesel::prelude::*;
use domain::{
    Available, Excerpt, ExcerptId, Gap, Keyed, Locale, Name, Person, PlayerId, Portal, PortalId,
    QuoteId, SceneId, ShortQuote, Story, StoryId, Storyline, StorylineId, Template,
};

use crate::article_rows::count;
use crate::news_rows::{ExcerptRow, SceneRow, StorylineRow, TextRow, template};
use crate::rows::{bad, id, name};
use crate::schema::{
    excerpt_texts, excerpts, portals, scenes, stories, story_paragraphs, story_texts, storylines,
    storylines_before,
};
use crate::{SaveError, SaveFile, articles, quotes, read};

pub(crate) fn begin(connection: &mut SqliteConnection, news: &News) -> Result<(), SaveError> {
    let News {
        portals: all,
        portal_logos,
        scenes: drawings,
        storylines: told,
        excerpts: pieces,
        quotes: said,
        stories: satire,
    } = news;
    for (id, portal) in all {
        let Portal {
            name,
            // Each text already has a portal that writes its kind of news.
            writes: _,
            region,
        } = portal;
        let logo = portal_logos.get(id).map(|Svg(text)| text);
        diesel::insert_into(portals::table)
            .values((
                portals::id.eq(id.to_string()),
                portals::name.eq(name.to_string()),
                portals::logo.eq(logo),
                portals::region.eq(region.as_ref().map(ToString::to_string)),
            ))
            .execute(connection)?;
    }
    for (id, (scene, Svg(drawing))) in drawings {
        diesel::insert_into(scenes::table)
            .values((SceneRow::new(id, scene), scenes::drawing.eq(drawing)))
            .execute(connection)?;
    }
    begin_storylines(connection, told)?;
    for (id, one) in pieces {
        excerpt(connection, id, one)?;
    }
    quotes::begin(connection, said)?;
    for (id, one) in satire {
        story(connection, id, one)?;
    }
    Ok(())
}

fn begin_storylines(
    connection: &mut SqliteConnection,
    all: &BTreeMap<StorylineId, Storyline<NewsFact>>,
) -> Result<(), SaveError> {
    for (id, storyline) in all {
        diesel::insert_into(storylines::table)
            .values(StorylineRow::new(id, storyline))
            .execute(connection)?;
    }
    for (id, storyline) in all {
        for other in storyline.before() {
            diesel::insert_into(storylines_before::table)
                .values((
                    storylines_before::storyline.eq(id.to_string()),
                    storylines_before::other.eq(other.to_string()),
                ))
                .execute(connection)?;
        }
    }
    Ok(())
}

fn excerpt(
    connection: &mut SqliteConnection,
    id: &ExcerptId,
    excerpt: &Excerpt<NewsFact>,
) -> Result<(), SaveError> {
    diesel::insert_into(excerpts::table)
        .values(ExcerptRow::new(id, excerpt))
        .execute(connection)?;
    for (place, (language, words)) in (1..).zip(excerpt.texts.iter()) {
        diesel::insert_into(excerpt_texts::table)
            .values((
                excerpt_texts::excerpt.eq(id.to_string()),
                excerpt_texts::place.eq::<i32>(place),
                excerpt_texts::language.eq(language.to_string()),
                excerpt_texts::words.eq(words.to_string()),
            ))
            .execute(connection)?;
    }
    Ok(())
}

fn story(connection: &mut SqliteConnection, id: &StoryId, story: &Story) -> Result<(), SaveError> {
    diesel::insert_into(stories::table)
        .values((
            stories::id.eq(id.to_string()),
            stories::portal.eq(story.portal.to_string()),
        ))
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
pub(crate) fn choices(connection: &mut SqliteConnection) -> Result<NewsChoices, SaveError> {
    let rows: Vec<(String, Option<String>)> = portals::table
        .select((portals::id, portals::region))
        .load(connection)?;
    let portals = rows.iter().map(|(of, region)| {
        let region = region.as_ref().map(|region| id(region, "region", of));
        Ok((id(of, "id", of)?, region.transpose()?))
    });
    let portals = portals.collect::<Result<_, SaveError>>()?;

    let before: Vec<(String, String)> = storylines_before::table.load(connection)?;
    let rows: Vec<StorylineRow> = storylines::table
        .select(StorylineRow::as_select())
        .load(connection)?;
    let storylines = rows.iter().map(|row| row.read(&before));
    let storylines = storylines.collect::<Result<_, _>>()?;

    let last_use = articles::last_stories(connection)?;
    let rows: Vec<(String, String)> = stories::table
        .select((stories::id, stories::portal))
        .load(connection)?;
    let satire = rows.iter().map(|(of, portal)| {
        let last = last_use.get(of).copied();
        Ok((id(of, "id", of)?, (id(portal, "portal", of)?, last)))
    });
    let satire = satire.collect::<Result<_, SaveError>>()?;

    let last_use = articles::last_scenes(connection)?;
    let rows: Vec<SceneRow> = scenes::table
        .select(SceneRow::as_select())
        .load(connection)?;
    let scenes = rows.iter().map(|row| {
        let (id, scene) = row.read()?;
        Ok((id, (scene, last_use.get(&row.id).copied())))
    });
    let scenes = scenes.collect::<Result<_, SaveError>>()?;

    let last = articles::last_number(connection)?;
    Ok(NewsChoices {
        portals,
        storylines,
        told: articles::told(connection)?,
        excerpts: available(connection)?,
        quotes: quotes::available(connection)?,
        satire,
        scenes,
        last_article: count(last, "number", "the last article")?,
    })
}

fn available(
    connection: &mut SqliteConnection,
) -> Result<BTreeMap<ExcerptId, Available<NewsFact>>, SaveError> {
    let texts = excerpt_texts::table
        .select((excerpt_texts::excerpt, excerpt_texts::words))
        .load(connection)?;
    let mut gaps = all_gaps(texts)?;
    let last_use = articles::last_excerpts(connection)?;
    let rows: Vec<ExcerptRow> = excerpts::table
        .select(ExcerptRow::as_select())
        .load(connection)?;
    rows.iter()
        .map(|row| {
            let (id, rule) = row.read()?;
            let available = Available {
                rule,
                gaps: gaps.remove(&row.id).unwrap_or_default(),
                last_used: last_use.get(&row.id).copied(),
            };
            Ok((id, available))
        })
        .collect()
}

/// What the game has to fill in for each thing, in any of its languages.
pub(crate) fn all_gaps(
    texts: Vec<(String, String)>,
) -> Result<BTreeMap<String, BTreeSet<Gap>>, SaveError> {
    let mut gaps: BTreeMap<String, BTreeSet<Gap>> = BTreeMap::new();
    for (of, words) in texts {
        let template = template(&words, &of)?;
        gaps.entry(of).or_default().extend(template.gaps());
    }
    Ok(gaps)
}

fn read_story(connection: &mut SqliteConnection, of: &StoryId) -> Result<Story, SaveError> {
    let of = of.to_string();
    let portal: String = stories::table
        .find(&of)
        .select(stories::portal)
        .first(connection)?;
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
            Ok((language, text.read(&body)?))
        })
        .collect::<Result<Vec<_>, SaveError>>()?;
    Ok(Story {
        portal: id(&portal, "portal", &of)?,
        texts: Keyed::new(texts).map_err(|_| bad(&of, "story", &of))?,
    })
}

fn read_excerpt(
    connection: &mut SqliteConnection,
    of: &ExcerptId,
) -> Result<Keyed<Template, Locale>, SaveError> {
    let of = of.to_string();
    let rows: Vec<(String, String)> = excerpt_texts::table
        .filter(excerpt_texts::excerpt.eq(&of))
        .order(excerpt_texts::place)
        .select((excerpt_texts::language, excerpt_texts::words))
        .load(connection)?;
    texts(&rows, ("excerpt", &of))
}

/// The words in each language. Without any, the save has no such thing.
pub(crate) fn texts(
    rows: &[(String, String)],
    (what, of): (&'static str, &str),
) -> Result<Keyed<Template, Locale>, SaveError> {
    in_each_language(rows, (what, of), |words| template(words, of))
}

/// Something in each language. `rows` has the code of each one.
pub(crate) fn in_each_language<T>(
    rows: &[(String, String)],
    (what, of): (&'static str, &str),
    read: impl Fn(&str) -> Result<T, SaveError>,
) -> Result<Keyed<T, Locale>, SaveError> {
    let texts = rows
        .iter()
        .map(|(code, words)| {
            let language = Locale::new(code).ok_or_else(|| bad(code, "language", of))?;
            Ok((language, read(words)?))
        })
        .collect::<Result<Vec<_>, SaveError>>()?;
    Keyed::new(texts).map_err(|_| bad(of, what, of))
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
        Ok(articles::newest(&mut self.connection, portal, most)?)
    }

    fn article(&mut self, number: u32) -> Result<Option<KeptArticle>, BrokenSave> {
        Ok(articles::one(&mut self.connection, number)?)
    }

    fn excerpt(&mut self, id: &ExcerptId) -> Result<Keyed<Template, Locale>, BrokenSave> {
        Ok(read_excerpt(&mut self.connection, id)?)
    }

    fn quote(&mut self, id: &QuoteId) -> Result<Keyed<Template, Locale>, BrokenSave> {
        Ok(quotes::read(&mut self.connection, id)?)
    }

    fn short_quote(&mut self, id: &QuoteId) -> Result<Keyed<ShortQuote, Locale>, BrokenSave> {
        Ok(quotes::read_short(&mut self.connection, id)?)
    }

    fn player(&mut self, id: &PlayerId) -> Result<Person, BrokenSave> {
        Ok(read::person(&mut self.connection, id)?)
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
