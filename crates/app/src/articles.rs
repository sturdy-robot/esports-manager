// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the news page shows.

mod facts;

use domain::{
    Locale, Name, Occasion, Part, PortalId, SceneId, Story, StoryId, StoryText, Template,
};

use serde::Serialize;
use specta::Type;

use self::facts::Facts;
use crate::{Article, BrokenSave, KeptArticle, Save, Svg, TeamSummary, TournamentSummary};

/// How many articles of the same portal come beside one.
const MOST_MORE: u32 = 3;

/// A team without a main colour, in a drawing.
const NO_COLOUR: &str = "#8a94a0";

/// The colours of a drawing for satire, which has no teams.
const SATIRE: [&str; 2] = ["#b4cf4a", "#e8b66b"];

/// The articles of a career, and what they are made of.
pub trait NewsArchive: Save {
    /// The newest articles, at most this many, and only those of a portal if one
    /// is given. The newest comes first.
    ///
    /// # Errors
    ///
    /// Returns an error if the save is damaged, as every method here does.
    fn articles(
        &mut self,
        portal: Option<&PortalId>,
        most: u32,
    ) -> Result<Vec<KeptArticle>, BrokenSave>;

    /// One article, or nothing if the save doesn't have it.
    ///
    /// # Errors
    ///
    /// See [`NewsArchive::articles`].
    fn article(&mut self, number: u32) -> Result<Option<KeptArticle>, BrokenSave>;

    /// A story in every language that it has.
    ///
    /// # Errors
    ///
    /// Also returns an error if the save has no such story.
    fn story(&mut self, id: &StoryId) -> Result<Story, BrokenSave>;

    /// The name of a portal, and its logo.
    ///
    /// # Errors
    ///
    /// Also returns an error if the save has no such portal.
    fn portal(&mut self, id: &PortalId) -> Result<(Name, Option<Svg>), BrokenSave>;

    /// The drawing of a scene, in no colours yet.
    ///
    /// # Errors
    ///
    /// Also returns an error if the save has no such scene.
    fn drawing(&mut self, id: &SceneId) -> Result<Svg, BrokenSave>;
}

/// The newest articles.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct ArticleList {
    /// The newest comes first.
    pub articles: Vec<ArticleCard>,
    /// Whether the career has older ones.
    pub has_more: bool,
}

/// What a list shows of an article.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct ArticleCard {
    /// Names it in this career.
    pub number: u32,
    /// The day it came out, such as `2027-02-10`.
    pub day: String,
    /// Who wrote it.
    pub portal: PortalSummary,
    /// The biggest words.
    pub headline: String,
    /// What it is about.
    pub summary: String,
    /// The drawing on top, as the text of an SVG picture in the teams' colours.
    /// A world can have none that fits.
    pub drawing: Option<String>,
    /// Whether to show the drawing the other way round, because the winner is on
    /// the right.
    pub is_mirrored: bool,
    /// How the match ended, if it is about one.
    pub result: Option<ArticleResult>,
}

/// What every mention of a portal needs.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct PortalSummary {
    /// Its name.
    pub name: String,
    /// Its logo, as the text of an SVG picture. Not every portal has one.
    pub logo: Option<String>,
}

/// The match that an article is about.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct ArticleResult {
    /// The team that the match lists first, on the left of a picture.
    pub first: ArticleSide,
    /// The other team.
    pub second: ArticleSide,
}

/// One team in the result of a match.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct ArticleSide {
    /// Which team.
    pub team: TeamSummary,
    /// The games that it won.
    pub won: u8,
}

/// A whole article.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct ArticlePage {
    /// What the list shows of it.
    pub card: ArticleCard,
    /// Its paragraphs, each in pieces.
    pub body: Vec<Vec<Word>>,
    /// The newest articles of the same portal, without this one.
    pub more: Vec<ArticleCard>,
}

/// A piece of a paragraph.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Word {
    /// Words to show as they are.
    Text(String),
    /// A team, which leads to its page.
    Team(TeamSummary),
    /// A tournament, which leads to its page.
    Tournament(TournamentSummary),
}

/// Shows the newest articles in this language, such as `pt-BR`.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn articles(
    save: &mut impl NewsArchive,
    language: &str,
    most: u32,
) -> Result<ArticleList, BrokenSave> {
    let mut kept = save.articles(None, most.saturating_add(1))?;
    let most = usize::try_from(most).unwrap_or(usize::MAX);
    let has_more = kept.len() > most;
    kept.truncate(most);
    Ok(ArticleList {
        articles: cards(save, kept, language)?,
        has_more,
    })
}

/// Shows one article in this language, or nothing if the career doesn't have it.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn article(
    save: &mut impl NewsArchive,
    number: u32,
    language: &str,
) -> Result<Option<ArticlePage>, BrokenSave> {
    let Some(kept) = save.article(number)? else {
        return Ok(None);
    };
    let telling = Telling::read(save, &kept.article, language)?;
    // One more, because this one can be among them.
    let mut others = save.articles(Some(&telling.story.portal), MOST_MORE + 1)?;
    others.retain(|other| other.number != number);
    others.truncate(usize::try_from(MOST_MORE).unwrap_or(usize::MAX));
    let body = telling.text().map_or(&[][..], |text| &text.body);
    Ok(Some(ArticlePage {
        body: body.iter().map(|text| telling.words(text)).collect(),
        more: cards(save, others, language)?,
        card: telling.card(save, &kept)?,
    }))
}

fn cards(
    save: &mut impl NewsArchive,
    kept: Vec<KeptArticle>,
    language: &str,
) -> Result<Vec<ArticleCard>, BrokenSave> {
    let card = |one: KeptArticle| Telling::read(save, &one.article, language)?.card(save, &one);
    kept.into_iter().map(card).collect()
}

/// A story with what it is about.
struct Telling {
    story: Story,
    /// The language that the story is told in. It may not have the user's.
    language: Locale,
    about: Option<Facts>,
}

impl Telling {
    fn read(
        save: &mut impl NewsArchive,
        article: &Article,
        language: &str,
    ) -> Result<Self, BrokenSave> {
        let about = article.about.as_ref();
        let story = save.story(&article.story)?;
        let wanted = Locale::new(language).unwrap_or_else(Locale::english);
        Ok(Self {
            language: story.language_for(&wanted).clone(),
            story,
            about: about.map(|about| Facts::read(save, about)).transpose()?,
        })
    }

    fn text(&self) -> Option<&StoryText> {
        self.story.texts.get(&self.language)
    }

    fn card(
        &self,
        save: &mut impl NewsArchive,
        KeptArticle { number, article }: &KeptArticle,
    ) -> Result<ArticleCard, BrokenSave> {
        let (name, logo) = save.portal(&self.story.portal)?;
        let text = self.text();
        let plain =
            |part: Option<&Template>| part.map_or_else(String::new, |part| self.plain(part));
        let scene = article.scene.as_ref();
        let drawing = scene.map(|scene| save.drawing(scene)).transpose()?;
        Ok(ArticleCard {
            number: *number,
            day: article.day.to_string(),
            portal: PortalSummary {
                name: name.to_string(),
                logo: logo.map(|Svg(text)| text),
            },
            headline: plain(text.map(|text| &text.headline)),
            summary: plain(text.map(|text| &text.summary)),
            drawing: drawing.map(|drawing| self.paint(&drawing)),
            is_mirrored: self
                .about
                .as_ref()
                .is_some_and(|facts| facts.is_winner_second),
            result: self.about.as_ref().map(Facts::result),
        })
    }

    /// Gives a drawing its two colours.
    fn paint(&self, Svg(drawing): &Svg) -> String {
        let satire = SATIRE.map(str::to_owned);
        let plain = [NO_COLOUR; 2].map(str::to_owned);
        let [first, second] = match (&self.about, self.story.when) {
            (Some(facts), _) => &facts.colours,
            (None, Occasion::Anytime) => &satire,
            (None, Occasion::Match { .. }) => &plain,
        };
        drawing
            .replace("var(--a)", first)
            .replace("var(--b)", second)
    }

    fn plain(&self, template: &Template) -> String {
        self.words(template).iter().map(Word::text).collect()
    }

    fn words(&self, template: &Template) -> Vec<Word> {
        let about = self.about.as_ref();
        let mut words: Vec<Word> = Vec::new();
        for part in template.parts() {
            let word = match part {
                Part::Text(text) => {
                    let ends = words.last().is_some_and(Word::ends_a_sentence);
                    let text = text.strip_prefix('.').filter(|_| ends).unwrap_or(text);
                    Some(Word::Text(text.to_owned()))
                }
                // Only a story about a match has gaps.
                Part::Fill(fill) => about.and_then(|about| about.word(*fill)),
                Part::Form(forms, of) => {
                    about.and_then(|about| about.form(forms, *of, &self.language))
                }
            };
            words.extend(word.filter(|word| !word.text().is_empty()));
        }
        words
    }
}

impl Word {
    fn text(&self) -> &str {
        match self {
            Self::Text(text) => text,
            Self::Team(team) => &team.name,
            Self::Tournament(tournament) => &tournament.name,
        }
    }

    /// Some names end with a mark of their own, and "Boom!." looks wrong.
    fn ends_a_sentence(&self) -> bool {
        self.text().ends_with(['!', '?', '.'])
    }
}

#[cfg(test)]
mod tests;
