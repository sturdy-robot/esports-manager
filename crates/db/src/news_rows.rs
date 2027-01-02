// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the news is made of, as rows.

use std::sync::LazyLock;

use app::NewsFact;
use diesel::prelude::*;
use diesel::sqlite::Sqlite;
use domain::{
    Excerpt, ExcerptId, Gap, NewsKind, Place, RegionSide, Rule, Scene, SceneId, Size, StoryId,
    StoryText, Storyline, StorylineId, Subject, Template,
};

use crate::SaveError;
use crate::rows::{bad, id};
use crate::schema::{excerpts, scenes, story_texts, storylines};

/// Writes facts as a package does, with a space between two of them.
pub(crate) fn facts_text(facts: &[NewsFact]) -> String {
    let facts: Vec<String> = facts.iter().map(ToString::to_string).collect();
    facts.join(" ")
}

pub(crate) fn facts(text: &str, of: &str) -> Result<Vec<NewsFact>, SaveError> {
    let facts = text.split_whitespace();
    facts
        .map(|fact| fact.parse().map_err(|_| bad(fact, "fact", of)))
        .collect()
}

/// Finds which of these has this name.
pub(crate) fn named<T: Copy>(
    all: impl IntoIterator<Item = T>,
    name: impl Fn(T) -> &'static str,
    (text, what, of): (&str, &'static str, &str),
) -> Result<T, SaveError> {
    let mut all = all.into_iter();
    all.find(|one| name(*one) == text)
        .ok_or_else(|| bad(text, what, of))
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = scenes, check_for_backend(Sqlite))]
pub(crate) struct SceneRow {
    pub(crate) id: String,
    kind: String,
    facts: String,
}

impl SceneRow {
    pub(crate) fn new(id: &SceneId, scene: &Scene<NewsFact>) -> Self {
        let Scene { kind, when } = scene;
        Self {
            id: id.to_string(),
            kind: kind_text(*kind).to_owned(),
            facts: facts_text(when),
        }
    }

    pub(crate) fn read(&self) -> Result<(SceneId, Scene<NewsFact>), SaveError> {
        let of = &self.id;
        let kind = named(NewsKind::ALL, kind_text, (&self.kind, "kind of news", of))?;
        let when = facts(&self.facts, of)?;
        Ok((id(of, "id", of)?, Scene { kind, when }))
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = storylines, check_for_backend(Sqlite))]
pub(crate) struct StorylineRow {
    id: String,
    size: String,
    facts: String,
}

impl StorylineRow {
    pub(crate) fn new(id: &StorylineId, storyline: &Storyline<NewsFact>) -> Self {
        Self {
            id: id.to_string(),
            size: size_text(storyline.size()).to_owned(),
            facts: facts_text(storyline.facts()),
        }
    }

    /// `before` has every storyline with one that it takes the place of.
    pub(crate) fn read(
        &self,
        before: &[(String, String)],
    ) -> Result<(StorylineId, Storyline<NewsFact>), SaveError> {
        let of = &self.id;
        let sizes = [Size::Small, Size::Big, Size::Huge, Size::Historic];
        let size = named(sizes, size_text, (&self.size, "size", of))?;
        let own = before.iter().filter(|(storyline, _)| storyline == of);
        let before = own.map(|(_, other)| id(other, "storyline", of));
        let storyline = Storyline::new(
            size,
            facts(&self.facts, of)?,
            before.collect::<Result<_, _>>()?,
        );
        let storyline = storyline.map_err(|_| bad(&self.facts, "facts", of))?;
        Ok((id(of, "id", of)?, storyline))
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = excerpts, check_for_backend(Sqlite))]
pub(crate) struct ExcerptRow {
    pub(crate) id: String,
    portal: String,
    part: String,
    storyline: Option<String>,
    facts: String,
    unless: String,
    side: Option<String>,
    harsh: bool,
}

impl ExcerptRow {
    pub(crate) fn new(id: &ExcerptId, excerpt: &Excerpt<NewsFact>) -> Self {
        let Rule {
            portal,
            place,
            subject,
            unless,
            side,
            is_harsh,
        } = &excerpt.rule;
        let (storyline, facts) = match subject {
            Subject::Any => (None, String::new()),
            Subject::Storyline(storyline) => (Some(storyline.to_string()), String::new()),
            Subject::Facts(facts) => (None, facts_text(facts)),
        };
        Self {
            id: id.to_string(),
            portal: portal.to_string(),
            part: part_text(*place).to_owned(),
            storyline,
            facts,
            unless: facts_text(unless),
            side: side.map(|side| side_text(side).to_owned()),
            harsh: *is_harsh,
        }
    }

    pub(crate) fn read(&self) -> Result<(ExcerptId, Rule<NewsFact>), SaveError> {
        let of = &self.id;
        let facts_of_it = facts(&self.facts, of)?;
        let subject = match &self.storyline {
            Some(storyline) => Subject::Storyline(id(storyline, "storyline", of)?),
            None if facts_of_it.is_empty() => Subject::Any,
            None => Subject::Facts(facts_of_it),
        };
        let sides = [RegionSide::Won, RegionSide::Lost];
        let side = self.side.as_ref();
        let side = side.map(|side| named(sides, side_text, (side, "side", of)));
        let rule = Rule {
            portal: id(&self.portal, "portal", of)?,
            place: named(Place::ALL, part_text, (&self.part, "part", of))?,
            subject,
            unless: facts(&self.unless, of)?,
            side: side.transpose()?,
            is_harsh: self.harsh,
        };
        Ok((id(of, "id", of)?, rule))
    }
}

/// Reads a text that the game fills in. Anything that the game doesn't know is a
/// damaged save.
pub(crate) fn template(text: &str, of: &str) -> Result<Template, SaveError> {
    /// A save has thousands of texts, and they all know the same gaps.
    static GAPS: LazyLock<Vec<Gap>> = LazyLock::new(NewsFact::every_gap);
    let read = Template::new(text, &GAPS);
    read.map_err(|found| bad(&found, "text", of))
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

    pub(crate) fn read(&self, body: &[String]) -> Result<StoryText, SaveError> {
        // Nothing from the game is in satire.
        let template = |text: &String| {
            let read = Template::new(text, &[]);
            read.map_err(|found| bad(&found, "text", &self.story))
        };
        Ok(StoryText {
            headline: template(&self.headline)?,
            summary: template(&self.summary)?,
            body: body.iter().map(template).collect::<Result<_, _>>()?,
        })
    }
}

const fn size_text(size: Size) -> &'static str {
    match size {
        Size::Small => "small",
        Size::Big => "big",
        Size::Huge => "huge",
        Size::Historic => "historic",
    }
}

const fn part_text(place: Place) -> &'static str {
    match place {
        Place::Title => "title",
        Place::Summary => "summary",
        Place::Result => "result",
        Place::Detail => "detail",
        Place::WinnerSays => "winner_says",
        Place::LoserSays => "loser_says",
        Place::Next => "next",
        Place::TauntTitle => "taunt_title",
        Place::TauntSummary => "taunt_summary",
        Place::Opening => "opening",
        Place::TalkerSays => "talker_says",
        Place::TargetSays => "target_says",
        Place::Record => "record",
    }
}

const fn side_text(side: RegionSide) -> &'static str {
    match side {
        RegionSide::Won => "won",
        RegionSide::Lost => "lost",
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
