// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the portals write each day.

mod desk;
mod filler;
mod scoop;
mod speakers;
mod stage;
mod stars;
mod taunt;
mod trash_talk;

use std::collections::BTreeMap;

use domain::{
    Available, AvailableQuote, Chance, Date, Effect, ExcerptId, PlayerId, PortalId, QuoteId,
    RegionId, Scene, SceneId, StoryId, Storyline, StorylineId, TeamId, Told, Tone, TournamentId,
    Weekday, Words, has_satire,
};

use moba::RoleId;

use self::desk::Desk;
use self::scoop::MatchScoop;
pub(crate) use self::stage::at;
pub(crate) use self::taunt::about_taunt;
use self::trash_talk::matches_with_words;
use crate::news_fact::NewsFact;
use crate::random::stream;
use crate::results::DayResult;
use crate::{AboutTaunt, BrokenSave, DueMatch, FIRST_SEASON, Save};

/// Something that a portal wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Article {
    /// The day it came out.
    pub day: Date,
    /// Who wrote it.
    pub portal: PortalId,
    /// The drawing on top, if the world has one for it.
    pub scene: Option<SceneId>,
    /// What it says.
    pub content: ArticleContent,
}

/// What an article is made of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArticleContent {
    /// A whole story, which never happened.
    Satire(StoryId),
    /// Excerpts about a match.
    Match(MatchArticle),
    /// Excerpts about a player who provokes a rival.
    Taunt(TauntArticle),
}

/// An article about a player who provokes a rival.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TauntArticle {
    /// What happened.
    pub about: AboutTaunt,
    /// Its title, its summary and its paragraphs, in this order.
    pub excerpts: Vec<UsedExcerpt>,
}

/// An article about a match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchArticle {
    /// The match.
    pub about: AboutMatch,
    /// Its title, its summary and its paragraphs, in this order.
    pub excerpts: Vec<UsedExcerpt>,
    /// The storylines that it tells. The one that leads comes first.
    pub storylines: Vec<UsedStoryline>,
}

/// What every article about a match knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AboutMatch {
    /// Where it was played.
    pub tournament: TournamentId,
    /// Who won.
    pub winner: TeamId,
    /// Who lost.
    pub loser: TeamId,
    /// The games that the winner won, and those that it lost.
    pub games: (u8, u8),
    /// Whether the match lists the winner second, so a picture has it on the right.
    pub is_winner_second: bool,
}

/// An excerpt in an article, with what the game filled in that day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsedExcerpt {
    /// Which one.
    pub id: ExcerptId,
    /// Chooses between words that say the same.
    pub pick: u32,
    /// What each gap stands for, by its name. The teams, the score and the
    /// tournament aren't here, because the article has them. The player that it is
    /// about always is.
    pub values: BTreeMap<String, Value>,
    /// What someone says after it. They are the `speaker` of the values, which also
    /// have what the quote names.
    pub said: Option<UsedQuote>,
}

/// A quote in an article.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsedQuote {
    /// Which one.
    pub id: QuoteId,
    /// Chooses between words that say the same.
    pub pick: u32,
}

/// What a gap of a text stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// A team.
    Team(TeamId),
    /// A player.
    Player(PlayerId),
    /// One of the roles that a text has words for.
    Role(RoleId),
    /// Something to count.
    Number(u32),
    /// A place in a table, from 1.
    Place(u32),
    /// A day of the week.
    Weekday(Weekday),
    /// The few words of a quote that a title has.
    Said(QuoteId),
    /// Something that is the same in every language, such as `5–2`.
    Text(String),
}

/// A storyline that an article told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsedStoryline {
    /// Which one.
    pub id: StorylineId,
    /// The team it was about.
    pub team: TeamId,
    /// How long the run was, if it was about one.
    pub run: Option<u32>,
}

/// An article in a save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptArticle {
    /// Names it in this career. The first one is 1, and a later one is higher.
    pub number: u32,
    /// What it is.
    pub article: Article,
}

/// What the portals can choose from, and the article in which each was used last.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NewsChoices {
    /// Where the readers of each portal are. Nothing means everywhere.
    pub portals: BTreeMap<PortalId, Option<RegionId>>,
    /// What makes a match worth telling.
    pub storylines: BTreeMap<StorylineId, Storyline<NewsFact>>,
    /// When the news last told a storyline about a team.
    pub told: BTreeMap<(StorylineId, TeamId), Told>,
    /// When each excerpt fits.
    pub excerpts: BTreeMap<ExcerptId, Available<NewsFact>>,
    /// What people can say, and when.
    pub quotes: BTreeMap<QuoteId, AvailableQuote<NewsFact>>,
    /// Who tells each satirical story.
    pub satire: BTreeMap<StoryId, (PortalId, Option<u32>)>,
    /// What each drawing is for.
    pub scenes: BTreeMap<SceneId, (Scene<NewsFact>, Option<u32>)>,
    /// The number of the last article, or 0 without any.
    pub last_article: u32,
}

/// Writes about today's matches: the user's, and of the others in the user's
/// leagues those with trash talk before them and the most surprising one. The
/// user's comes last, so it leads the news. `new`
/// has the matches that today's results made known.
pub(crate) fn about_matches(
    save: &mut dyn Save,
    today: Date,
    results: &[DayResult],
    new: &[DueMatch],
) -> Result<Vec<Article>, BrokenSave> {
    let team = save.now()?.team;
    let mut others = Vec::new();
    let mut own = Vec::new();
    for result in results.iter().filter_map(Won::new) {
        if [result.winner, result.loser].contains(&&team) {
            own.push(result);
        } else if is_league_of(save, &team, &result)? {
            others.push(result);
        }
    }
    let with_words = matches_with_words(save, today)?;
    let surprise = (0..).zip(&others).min_by_key(|(_, result)| result.chance);
    let surprise: Option<usize> = surprise.map(|(place, _)| place);
    let told = (0..)
        .zip(others)
        .filter(|(place, result)| Some(*place) == surprise || with_words.contains(&result.due.id));
    let matches: Vec<_> = told.map(|(_, result)| result).chain(own).collect();
    if matches.is_empty() {
        return Ok(Vec::new());
    }
    let random = stream(save.seed()?, &format!("news:{today}"));
    let mut desk = Desk::open(save, today, random)?;
    for result in matches {
        let scoop = MatchScoop::gather(save, &result, (results, new), &desk.choices.portals)?;
        let tone = tone(save, &team, &result, &scoop)?;
        desk.write(&result, &scoop, tone);
    }
    Ok(desk.articles)
}

/// Writes at the end of a day: about its matches, and sometimes satire.
pub(crate) fn at_night(
    save: &mut dyn Save,
    today: Date,
    results: &[DayResult],
    new: &[DueMatch],
) -> Result<Vec<Article>, BrokenSave> {
    let mut articles = about_matches(save, today, results, new)?;
    // Most days have none, and then there is nothing to read.
    let mut random = stream(save.seed()?, &format!("satire:{today}"));
    if has_satire(&mut random) {
        let mut desk = Desk::open(save, today, random)?;
        desk.joke();
        articles.append(&mut desk.articles);
    }
    Ok(articles)
}

/// A match with a winner.
struct Won<'a> {
    due: &'a DueMatch,
    result: &'a DayResult,
    winner: &'a TeamId,
    loser: &'a TeamId,
    games: (u8, u8),
    /// The chance that the winner had.
    chance: Chance,
}

impl<'a> Won<'a> {
    fn new(result: &'a DayResult) -> Option<Self> {
        let DayResult {
            due, score, chance, ..
        } = result;
        let (first, second) = &due.game.teams;
        let (own, other) = score.games();
        let (winner, loser, games, chance) = match own.cmp(&other) {
            std::cmp::Ordering::Greater => (first, second, (own, other), *chance),
            std::cmp::Ordering::Less => (second, first, (other, own), chance.against()),
            std::cmp::Ordering::Equal => return None,
        };
        Some(Self {
            due,
            result,
            winner,
            loser,
            games,
            chance,
        })
    }

    fn is_winner_second(&self) -> bool {
        self.winner == &self.due.game.teams.1
    }

    /// The results of today that came before this one. A deciding game comes after
    /// another match of the same day.
    fn earlier<'b>(&self, today: &'b [DayResult]) -> &'b [DayResult] {
        let place = today.iter().position(|one| one.due.id == self.due.id);
        let earlier = place.and_then(|place| today.get(..place));
        earlier.unwrap_or_default()
    }

    fn about(&self) -> AboutMatch {
        AboutMatch {
            tournament: self.due.id.tournament.clone(),
            winner: self.winner.clone(),
            loser: self.loser.clone(),
            games: self.games,
            is_winner_second: self.is_winner_second(),
        }
    }
}

/// Whether the user's team plays in the same tournament.
fn is_league_of(save: &mut dyn Save, team: &TeamId, result: &Won<'_>) -> Result<bool, BrokenSave> {
    let kept = save.tournament(&result.due.id.tournament)?;
    Ok(kept.is_some_and(|kept| kept.tournament.teams.as_slice().contains(team)))
}

/// Nobody's own team gets harsh news for a normal defeat. A background can change
/// that for a season, and so does losing to another region as the favourite.
fn tone(
    save: &mut dyn Save,
    team: &TeamId,
    result: &Won<'_>,
    scoop: &MatchScoop<'_>,
) -> Result<Tone, BrokenSave> {
    if result.loser != team {
        return Ok(Tone::Any);
    }
    let is_new = result.due.id.season == FIRST_SEASON;
    if is_new && save.effects()?.contains(&Effect::HarsherNews) {
        return Ok(Tone::Harsh);
    }
    let was_favourite = result.chance < result.chance.against();
    Ok(if was_favourite && scoop.is_between_regions() {
        Tone::Any
    } else {
        Tone::Kind
    })
}

impl NewsChoices {
    fn words(&self) -> Words<'_, NewsFact> {
        Words {
            excerpts: &self.excerpts,
            quotes: &self.quotes,
        }
    }

    /// Remembers what a new article used, so the next one takes something else.
    pub(crate) fn note(&mut self, article: &Article) {
        self.last_article += 1;
        let number = self.last_article;
        let scene = article.scene.as_ref();
        if let Some((_, last_used)) = scene.and_then(|scene| self.scenes.get_mut(scene)) {
            *last_used = Some(number);
        }
        match &article.content {
            ArticleContent::Satire(story) => {
                if let Some((_, last_used)) = self.satire.get_mut(story) {
                    *last_used = Some(number);
                }
            }
            ArticleContent::Taunt(article) => self.note_words(&article.excerpts, number),
            ArticleContent::Match(article) => {
                self.note_words(&article.excerpts, number);
                for UsedStoryline { id, team, run } in &article.storylines {
                    let told = Told {
                        article: number,
                        run: run.and_then(|run| usize::try_from(run).ok()),
                    };
                    self.told.insert((id.clone(), team.clone()), told);
                }
            }
        }
    }

    fn note_words(&mut self, all: &[UsedExcerpt], number: u32) {
        for used in all {
            if let Some(one) = self.excerpts.get_mut(&used.id) {
                one.last_used = Some(number);
            }
            let said = used.said.as_ref();
            if let Some(one) = said.and_then(|said| self.quotes.get_mut(&said.id)) {
                one.last_used = Some(number);
            }
        }
    }
}

#[cfg(test)]
mod tests;
