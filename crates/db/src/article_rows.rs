// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The articles of a career, as rows.

use std::collections::BTreeMap;

use app::{AboutMatch, Article, ArticleContent, UsedExcerpt, UsedQuote, UsedStoryline, Value};
use diesel::prelude::*;
use diesel::sqlite::Sqlite;
use domain::Weekday;

use crate::SaveError;
use crate::rows::{bad, id};
use crate::schema::{
    article_excerpts, article_quotes, article_storylines, article_values, articles,
};

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = articles, check_for_backend(Sqlite))]
pub(crate) struct ArticleRow {
    pub(crate) number: i32,
    pub(crate) day: String,
    pub(crate) portal: String,
    pub(crate) scene: Option<String>,
    pub(crate) story: Option<String>,
    tournament: Option<String>,
    winner: Option<String>,
    loser: Option<String>,
    won: Option<i32>,
    lost: Option<i32>,
    winner_second: Option<i32>,
    pub(crate) taunt: Option<i32>,
}

impl ArticleRow {
    /// `taunt` is its row, if the article is about one.
    pub(crate) fn new(number: i32, article: &Article, taunt: Option<i32>) -> Self {
        let Article {
            day,
            portal,
            scene,
            content,
        } = article;
        let (story, of_match) = match content {
            ArticleContent::Satire(story) => (Some(story.to_string()), None),
            ArticleContent::Match(of_match) => (None, Some(of_match)),
            ArticleContent::Taunt(_) => (None, None),
        };
        let about = of_match.map(|of_match| &of_match.about);
        Self {
            number,
            day: day.to_string(),
            portal: portal.to_string(),
            scene: scene.as_ref().map(ToString::to_string),
            story,
            tournament: about.map(|about| about.tournament.to_string()),
            winner: about.map(|about| about.winner.to_string()),
            loser: about.map(|about| about.loser.to_string()),
            won: about.map(|about| about.games.0.into()),
            lost: about.map(|about| about.games.1.into()),
            winner_second: about.map(|about| about.is_winner_second.into()),
            taunt,
        }
    }

    pub(crate) fn about(&self, of: &str) -> Result<Option<AboutMatch>, SaveError> {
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
        Ok(Some(AboutMatch {
            tournament: id(tournament, "tournament", of)?,
            winner: id(winner, "winner", of)?,
            loser: id(loser, "loser", of)?,
            games: (games(won)?, games(lost)?),
            is_winner_second: second != 0,
        }))
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = article_storylines, check_for_backend(Sqlite))]
pub(crate) struct ToldRow {
    pub(crate) article: i32,
    place: i32,
    storyline: String,
    team: String,
    run: Option<i32>,
}

impl ToldRow {
    pub(crate) fn new(article: i32, place: i32, told: &UsedStoryline) -> Self {
        let UsedStoryline { id, team, run } = told;
        Self {
            article,
            place,
            storyline: id.to_string(),
            team: team.to_string(),
            run: run.map(|run| i32::try_from(run).unwrap_or(i32::MAX)),
        }
    }

    pub(crate) fn read(&self) -> Result<UsedStoryline, SaveError> {
        let of = format!("article {}", self.article);
        let run = self.run.map(|run| count(run, "run", &of));
        Ok(UsedStoryline {
            id: id(&self.storyline, "storyline", &of)?,
            team: id(&self.team, "team", &of)?,
            run: run.transpose()?,
        })
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = article_excerpts, check_for_backend(Sqlite))]
pub(crate) struct UsedRow {
    article: i32,
    pub(crate) place: i32,
    excerpt: String,
    pick: i64,
}

impl UsedRow {
    pub(crate) fn new(article: i32, place: i32, used: &UsedExcerpt) -> Self {
        Self {
            article,
            place,
            excerpt: used.id.to_string(),
            pick: used.pick.into(),
        }
    }

    /// `values` and `said` have those of the whole article.
    pub(crate) fn read(
        &self,
        (values, said): (&[ValueRow], &[SaidRow]),
        of: &str,
    ) -> Result<UsedExcerpt, SaveError> {
        let said = said.iter().find(|said| said.place == self.place);
        let own = values.iter().filter(|value| value.place == self.place);
        let values = own.map(|row| Ok((row.gap.clone(), row.read(of)?)));
        Ok(UsedExcerpt {
            id: id(&self.excerpt, "excerpt", of)?,
            pick: pick(self.pick, of)?,
            values: values.collect::<Result<BTreeMap<_, _>, SaveError>>()?,
            said: said.map(|said| said.read(of)).transpose()?,
        })
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = article_quotes, check_for_backend(Sqlite))]
pub(crate) struct SaidRow {
    article: i32,
    place: i32,
    quote: String,
    pick: i64,
}

impl SaidRow {
    pub(crate) fn new(article: i32, place: i32, said: &UsedQuote) -> Self {
        Self {
            article,
            place,
            quote: said.id.to_string(),
            pick: said.pick.into(),
        }
    }

    fn read(&self, of: &str) -> Result<UsedQuote, SaveError> {
        Ok(UsedQuote {
            id: id(&self.quote, "quote", of)?,
            pick: pick(self.pick, of)?,
        })
    }
}

fn pick(number: i64, of: &str) -> Result<u32, SaveError> {
    u32::try_from(number).map_err(|_| bad(&number, "pick", of))
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = article_values, check_for_backend(Sqlite))]
pub(crate) struct ValueRow {
    article: i32,
    place: i32,
    gap: String,
    kind: String,
    value: String,
}

impl ValueRow {
    pub(crate) fn new(article: i32, place: i32, gap: &str, value: &Value) -> Self {
        let (kind, value) = match value {
            Value::Team(team) => ("team", team.to_string()),
            Value::Player(player) => ("player", player.to_string()),
            Value::Role(role) => ("role", role.to_string()),
            Value::Number(number) => ("number", number.to_string()),
            Value::Place(place) => ("place", place.to_string()),
            Value::Weekday(day) => ("weekday", day.to_monday_one_offset().to_string()),
            Value::Said(quote) => ("quote", quote.to_string()),
            Value::Text(text) => ("text", text.clone()),
        };
        Self {
            article,
            place,
            gap: gap.to_owned(),
            kind: kind.to_owned(),
            value,
        }
    }

    fn read(&self, of: &str) -> Result<Value, SaveError> {
        let text = &self.value;
        let number = |what| text.parse().map_err(|_| bad(text, what, of));
        Ok(match self.kind.as_str() {
            "team" => Value::Team(id(text, "team", of)?),
            "player" => Value::Player(id(text, "player", of)?),
            "role" => Value::Role(id(text, "role", of)?),
            "number" => Value::Number(number("number")?),
            "place" => Value::Place(number("place")?),
            "weekday" => {
                let day = text.parse().ok().map(Weekday::from_monday_one_offset);
                let day = day.and_then(Result::ok);
                Value::Weekday(day.ok_or_else(|| bad(text, "weekday", of))?)
            }
            "quote" => Value::Said(id(text, "quote", of)?),
            "text" => Value::Text(text.clone()),
            kind => return Err(bad(kind, "kind of value", of)),
        })
    }
}

pub(crate) fn count(number: i32, what: &'static str, of: &str) -> Result<u32, SaveError> {
    u32::try_from(number).map_err(|_| bad(&number, what, of))
}
