// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the news page shows.

mod facts;
mod pictures;

use domain::{
    ExcerptId, Gap, Keyed, Locale, Name, Part, Person, Pick, PlayerId, PortalId, SceneId, Story,
    StoryId, Template, shared_language,
};

use serde::Serialize;
use specta::Type;

use self::facts::{Facts, Filled};
pub use self::pictures::article_pictures;
use crate::{
    Article, ArticleContent, BrokenSave, KeptArticle, MatchArticle, Save, Svg, TeamSummary,
    TournamentSummary,
};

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

    /// The words of an excerpt in every language that it has.
    ///
    /// # Errors
    ///
    /// Also returns an error if the save has no such excerpt.
    fn excerpt(&mut self, id: &ExcerptId) -> Result<Keyed<Template, Locale>, BrokenSave>;

    /// Who a player is.
    ///
    /// # Errors
    ///
    /// Also returns an error if the save has no such player.
    fn player(&mut self, id: &PlayerId) -> Result<Person, BrokenSave>;

    /// A satirical story in every language that it has.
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
    /// A player.
    Player(ArticlePlayer),
}

/// What an article needs to mention a player.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ArticlePlayer {
    /// Their id, such as `player:pavio`.
    pub id: String,
    /// The name everyone knows them by.
    pub nickname: String,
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
    let mut others = save.articles(Some(&kept.article.portal), MOST_MORE + 1)?;
    others.retain(|other| other.number != number);
    others.truncate(usize::try_from(MOST_MORE).unwrap_or(usize::MAX));
    Ok(Some(ArticlePage {
        more: cards(save, others, language)?,
        card: telling.card(save, &kept)?,
        body: telling.body,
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

/// The words of an article in the language that it is shown in.
struct Telling {
    title: Vec<Word>,
    summary: Vec<Word>,
    body: Vec<Vec<Word>>,
    /// The match that it is about. Satire has none.
    about: Option<Facts>,
}

impl Telling {
    fn read(
        save: &mut impl NewsArchive,
        article: &Article,
        language: &str,
    ) -> Result<Self, BrokenSave> {
        let wanted = Locale::new(language).unwrap_or_else(Locale::english);
        match &article.content {
            ArticleContent::Satire(story) => Ok(Self::satire(&save.story(story)?, &wanted)),
            ArticleContent::Match(article) => Self::of_match(save, article, &wanted),
        }
    }

    /// Satire has no gaps, so its words are the same in every career.
    fn satire(story: &Story, wanted: &Locale) -> Self {
        let text = story.texts.get(story.language_for(wanted));
        let words = |template: &Template| words(template, Pick(0), |_| None, wanted);
        Self {
            title: text.map_or_else(Vec::new, |text| words(&text.headline)),
            summary: text.map_or_else(Vec::new, |text| words(&text.summary)),
            body: text.map_or_else(Vec::new, |text| text.body.iter().map(words).collect()),
            about: None,
        }
    }

    fn of_match(
        save: &mut impl NewsArchive,
        article: &MatchArticle,
        wanted: &Locale,
    ) -> Result<Self, BrokenSave> {
        let facts = Facts::read(save, &article.about)?;
        let mut excerpts = Vec::new();
        for used in &article.excerpts {
            let values = facts::values(save, &used.values)?;
            excerpts.push((used.pick, save.excerpt(&used.id)?, values));
        }
        let languages: Vec<Vec<&Locale>> = excerpts
            .iter()
            .map(|(_, texts, _)| texts.iter().map(|(language, _)| language).collect())
            .collect();
        let language = shared_language(&languages, wanted).unwrap_or(wanted);
        // The title and the summary come before the paragraphs.
        let mut parts = excerpts.iter().map(|(pick, texts, values)| {
            let fill = |gap: Gap| values.get(gap.as_str()).or_else(|| facts.get(gap));
            let text = texts.get(language);
            text.map_or_else(Vec::new, |text| words(text, Pick(*pick), fill, language))
        });
        let title = parts.next().unwrap_or_default();
        let summary = parts.next().unwrap_or_default();
        let body = parts.collect();
        Ok(Self {
            title,
            summary,
            body,
            about: Some(facts),
        })
    }

    fn card(
        &self,
        save: &mut impl NewsArchive,
        KeptArticle { number, article }: &KeptArticle,
    ) -> Result<ArticleCard, BrokenSave> {
        let (name, logo) = save.portal(&article.portal)?;
        let plain = |words: &[Word]| words.iter().map(Word::text).collect();
        let scene = article.scene.as_ref();
        let drawing = scene.map(|scene| save.drawing(scene)).transpose()?;
        let about = self.about.as_ref();
        Ok(ArticleCard {
            number: *number,
            day: article.day.to_string(),
            portal: PortalSummary {
                name: name.to_string(),
                logo: logo.map(|Svg(text)| text),
            },
            headline: plain(&self.title),
            summary: plain(&self.summary),
            drawing: drawing.map(|drawing| self.paint(&drawing)),
            is_mirrored: about.is_some_and(|facts| facts.is_winner_second),
            result: about.map(Facts::result),
        })
    }

    /// Gives a drawing its two colours.
    fn paint(&self, Svg(drawing): &Svg) -> String {
        let satire = SATIRE.map(str::to_owned);
        let about = self.about.as_ref();
        let [first, second] = about.map_or(&satire, |facts| &facts.colours);
        drawing
            .replace("var(--a)", first)
            .replace("var(--b)", second)
    }
}

/// The words of a text, with every gap filled in.
fn words<'a>(
    template: &Template,
    mut pick: Pick,
    fill: impl Fn(Gap) -> Option<&'a Filled>,
    language: &Locale,
) -> Vec<Word> {
    let mut words: Vec<Word> = Vec::new();
    for part in template.parts() {
        let word = match part {
            Part::Text(text) => {
                let ends = words.last().is_some_and(Word::ends_a_sentence);
                let text = text.strip_prefix('.').filter(|_| ends).unwrap_or(text);
                Some(Word::Text(text.to_owned()))
            }
            Part::Gap(gap) => fill(*gap).map(|filled| filled.word(language)),
            Part::Form(forms, of) => fill(*of).map(|filled| {
                let form = forms.of(filled.gender(language));
                Word::Text(form.to_owned())
            }),
            Part::OneOf(same) => pick.take(same).map(|words| Word::Text(words.to_owned())),
        };
        words.extend(word.filter(|word| !word.text().is_empty()));
    }
    words
}

impl Word {
    fn text(&self) -> &str {
        match self {
            Self::Text(text) => text,
            Self::Team(team) => &team.name,
            Self::Tournament(tournament) => &tournament.name,
            Self::Player(player) => &player.nickname,
        }
    }

    /// Some names end with a mark of their own, and "Boom!." looks wrong.
    fn ends_a_sentence(&self) -> bool {
        self.text().ends_with(['!', '?', '.'])
    }
}

#[cfg(test)]
mod tests;
