// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the news page shows.

mod aside;
mod facts;
mod pictures;
mod telling;
mod weekday;

use domain::{
    ExcerptId, Keyed, Locale, Name, Person, PlayerId, PortalId, QuoteId, SceneId, ShortQuote,
    Story, StoryId, Template,
};

use serde::Serialize;
use specta::Type;

pub use self::aside::{ArticleAside, NextMeeting, TalkAbout, TalkerAside, TargetAside};
pub use self::pictures::article_pictures;
use self::telling::Telling;
use crate::{BrokenSave, KeptArticle, Save, Svg, TeamSummary, TournamentSummary};

/// How many articles of the same portal come beside one.
const MOST_MORE: u32 = 3;

/// A team without a main colour, in a drawing.
const NO_COLOUR: &str = "#8a94a0";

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

    /// The words of a quote in every language that it has.
    ///
    /// # Errors
    ///
    /// Also returns an error if the save has no such quote.
    fn quote(&mut self, id: &QuoteId) -> Result<Keyed<Template, Locale>, BrokenSave>;

    /// The few words of a quote that a title has, in every language.
    ///
    /// # Errors
    ///
    /// Also returns an error if the save has no such quote, or it has no such words.
    fn short_quote(&mut self, id: &QuoteId) -> Result<Keyed<ShortQuote, Locale>, BrokenSave>;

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
    /// How the match ended, if it is about one that is over.
    pub result: Option<ArticleResult>,
    /// The two players, if it is about someone who provokes a rival.
    pub rivals: Option<ArticleRivals>,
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ArticleResult {
    /// The team that the match lists first, on the left of a picture.
    pub first: ArticleSide,
    /// The other team.
    pub second: ArticleSide,
}

/// Two players who play against each other soon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ArticleRivals {
    /// The one whose team the match lists first, on the left of a picture.
    pub first: ArticleFace,
    /// The other one.
    pub second: ArticleFace,
}

/// A player on top of an article.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ArticleFace {
    /// Who it is.
    pub player: ArticlePlayer,
    /// Their team.
    pub team: TeamSummary,
}

/// One team in the result of a match.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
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
    /// Its paragraphs.
    pub body: Vec<ArticleParagraph>,
    /// What it means for the user's team, and what the user can do about it. It goes
    /// away after the match.
    pub aside: Option<ArticleAside>,
    /// The newest articles of the same portal, without this one.
    pub more: Vec<ArticleCard>,
}

/// A paragraph of an article, in pieces.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct ArticleParagraph {
    /// Its words.
    pub words: Vec<Word>,
    /// What someone says after them, in their own words.
    pub quote: Option<Vec<Word>>,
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
        aside: aside::read(save, number)?,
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
