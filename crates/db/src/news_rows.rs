// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rows of the news, and how they become game types.

use app::{AboutMatch, Article, KeptArticle};
use diesel::prelude::*;
use diesel::sqlite::Sqlite;
use domain::{MatchEvent, NewsKind, Occasion, Scene, Story, StoryId, StoryText, Template};

use crate::SaveError;
use crate::rows::{bad, id};
use crate::schema::{articles, stories, story_texts};
use crate::tournament_rows::date;

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = stories, check_for_backend(Sqlite))]
pub(crate) struct StoryRow {
    pub(crate) id: String,
    pub(crate) portal: String,
    event: Option<String>,
    harsh: bool,
}

impl StoryRow {
    pub(crate) fn new(id: &StoryId, story: &Story) -> Self {
        let (event, harsh) = match story.when {
            Occasion::Match { event, is_harsh } => (Some(event_text(event)), is_harsh),
            Occasion::Anytime => (None, false),
        };
        Self {
            id: id.to_string(),
            portal: story.portal.to_string(),
            event: event.map(str::to_owned),
            harsh,
        }
    }

    pub(crate) fn when(&self) -> Result<Occasion, SaveError> {
        let Some(text) = &self.event else {
            return Ok(Occasion::Anytime);
        };
        Ok(Occasion::Match {
            event: event(text, &self.id)?,
            is_harsh: self.harsh,
        })
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = story_texts, check_for_backend(Sqlite))]
pub(crate) struct TextRow {
    story: String,
    pub(crate) place: i32,
    pub(crate) language: String,
    headline: String,
    summary: String,
}

impl TextRow {
    pub(crate) fn new(story: &StoryId, place: i32, language: String, text: &StoryText) -> Self {
        Self {
            story: story.to_string(),
            place,
            language,
            headline: text.headline.to_string(),
            summary: text.summary.to_string(),
        }
    }

    pub(crate) fn read(&self, body: &[String], when: Occasion) -> Result<StoryText, SaveError> {
        let template = |text: &String| {
            let read = Template::new(text, when.fills());
            read.map_err(|found| bad(&found, "text", &self.story))
        };
        Ok(StoryText {
            headline: template(&self.headline)?,
            summary: template(&self.summary)?,
            body: body.iter().map(template).collect::<Result<_, _>>()?,
        })
    }
}

/// The kind and the event of a scene. It has one of them.
pub(crate) const fn scene_texts(scene: Scene) -> (Option<&'static str>, Option<&'static str>) {
    match scene {
        Scene::Of(kind) => (Some(kind_text(kind)), None),
        Scene::When(event) => (None, Some(event_text(event))),
    }
}

pub(crate) fn scene(kind: Option<&str>, only: Option<&str>, of: &str) -> Result<Scene, SaveError> {
    if let Some(only) = only {
        return Ok(Scene::When(event(only, of)?));
    }
    let text = kind.unwrap_or_default();
    let known = NewsKind::ALL.into_iter();
    known
        .map(|kind| (kind_text(kind), kind))
        .find(|(known, _)| *known == text)
        .map(|(_, kind)| Scene::Of(kind))
        .ok_or_else(|| bad(text, "kind of news", of))
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = articles, check_for_backend(Sqlite))]
pub(crate) struct ArticleRow {
    number: i32,
    day: String,
    story: String,
    scene: Option<String>,
    tournament: Option<String>,
    winner: Option<String>,
    loser: Option<String>,
    won: Option<i32>,
    lost: Option<i32>,
    winner_second: Option<i32>,
    streak: Option<i32>,
}

impl ArticleRow {
    pub(crate) fn new(number: i32, article: &Article) -> Self {
        let Article {
            day,
            story,
            scene,
            about,
        } = article;
        let about = about.as_ref();
        let streak = about.and_then(|about| about.streak);
        Self {
            number,
            day: day.to_string(),
            story: story.to_string(),
            scene: scene.as_ref().map(ToString::to_string),
            tournament: about.map(|about| about.tournament.to_string()),
            winner: about.map(|about| about.winner.to_string()),
            loser: about.map(|about| about.loser.to_string()),
            won: about.map(|about| about.games.0.into()),
            lost: about.map(|about| about.games.1.into()),
            winner_second: about.map(|about| about.is_winner_second.into()),
            streak: streak.map(|streak| i32::try_from(streak).unwrap_or(i32::MAX)),
        }
    }

    pub(crate) fn read(&self) -> Result<KeptArticle, SaveError> {
        let of = format!("article {}", self.number);
        let scene = self.scene.as_ref();
        Ok(KeptArticle {
            number: count(self.number, "number", &of)?,
            article: Article {
                day: date(&self.day, &of)?,
                story: id(&self.story, "story", &of)?,
                scene: scene.map(|scene| id(scene, "scene", &of)).transpose()?,
                about: self.about(&of)?,
            },
        })
    }

    fn about(&self, of: &str) -> Result<Option<AboutMatch>, SaveError> {
        // The table has all of these or none.
        let (Some(tournament), Some(winner), Some(loser), Some(won), Some(lost), Some(second)) = (
            &self.tournament,
            &self.winner,
            &self.loser,
            self.won,
            self.lost,
            self.winner_second,
        ) else {
            return Ok(None);
        };
        let games = |games: i32| u8::try_from(games).map_err(|_| bad(&games, "games", of));
        let streak = self.streak.map(|streak| count(streak, "streak", of));
        Ok(Some(AboutMatch {
            tournament: id(tournament, "tournament", of)?,
            winner: id(winner, "winner", of)?,
            loser: id(loser, "loser", of)?,
            games: (games(won)?, games(lost)?),
            is_winner_second: second != 0,
            streak: streak.transpose()?,
        }))
    }
}

pub(crate) fn count(number: i32, what: &'static str, of: &str) -> Result<u32, SaveError> {
    u32::try_from(number).map_err(|_| bad(&number, what, of))
}

fn event(text: &str, of: &str) -> Result<MatchEvent, SaveError> {
    let known = MatchEvent::ALL.into_iter();
    known
        .map(|event| (event_text(event), event))
        .find(|(known, _)| *known == text)
        .map(|(_, event)| event)
        .ok_or_else(|| bad(text, "event", of))
}

const fn event_text(event: MatchEvent) -> &'static str {
    match event {
        MatchEvent::Upset => "upset",
        MatchEvent::WinningStreak => "winning_streak",
        MatchEvent::LosingStreak => "losing_streak",
        MatchEvent::Leader => "leader",
        MatchEvent::Close => "close",
        MatchEvent::Sweep => "sweep",
        MatchEvent::Win => "win",
    }
}

const fn kind_text(kind: NewsKind) -> &'static str {
    match kind {
        NewsKind::Results => "results",
        NewsKind::Transfers => "transfers",
        NewsKind::Rumours => "rumours",
        NewsKind::Patches => "patches",
        NewsKind::Awards => "awards",
        NewsKind::Interviews => "interviews",
        NewsKind::Satire => "satire",
        NewsKind::Community => "community",
    }
}
