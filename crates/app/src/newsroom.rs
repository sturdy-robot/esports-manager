// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the portals write each day.

use std::collections::BTreeMap;

use domain::{
    Candidate, Chance, Date, Effect, MatchFacts, Occasion, Play, Scene, SceneId, Standing, StoryId,
    TeamId, Tone, TournamentId, has_satire, satire, scene_for, story_about,
};
use rand_chacha::ChaCha8Rng;

use crate::random::stream;
use crate::results::DayResult;
use crate::{BrokenSave, DueMatch, FIRST_SEASON, KeptMatch, Save, draw};

/// A longer streak is never counted, because nobody has one.
const LONGEST_STREAK: u8 = u8::MAX;

/// A team leads a table after this many matches. Before, it says little.
const LEADS_AFTER: usize = 3;

/// Something that a portal wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Article {
    /// The day it came out.
    pub day: Date,
    /// The story it tells.
    pub story: StoryId,
    /// The drawing on top, if the world has one for it.
    pub scene: Option<SceneId>,
    /// The match it is about. Satire has none.
    pub about: Option<AboutMatch>,
}

/// What an article says about a match.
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
    /// How many matches the streak has, in a story about one.
    pub streak: Option<u32>,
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
    /// When each story fits.
    pub stories: BTreeMap<StoryId, (Occasion, Option<u32>)>,
    /// What each drawing is for.
    pub scenes: BTreeMap<SceneId, (Scene, Option<u32>)>,
    /// The number of the last article, or 0 without any.
    pub last_article: u32,
}

/// Writes about today's matches: the user's, and the most surprising of the
/// others in the user's leagues. The user's comes last, so it leads the news.
pub(crate) fn about_matches(
    save: &mut dyn Save,
    today: Date,
    results: &[DayResult],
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
    let surprise = others.into_iter().min_by_key(|result| result.chance);
    let matches: Vec<_> = surprise.into_iter().chain(own).collect();
    if matches.is_empty() {
        return Ok(Vec::new());
    }
    let mut desk = Desk::open(save, today, "news")?;
    for result in matches {
        let tone = tone(save, &team, &result)?;
        let facts = facts(save, &result, results)?;
        desk.write(&result, &facts, tone);
    }
    Ok(desk.articles)
}

/// Writes at the end of a day: about its matches, and sometimes satire.
pub(crate) fn at_night(
    save: &mut dyn Save,
    today: Date,
    results: &[DayResult],
) -> Result<Vec<Article>, BrokenSave> {
    let mut articles = about_matches(save, today, results)?;
    let mut desk = Desk::open(save, today, "satire")?;
    if has_satire(&mut desk.random) {
        desk.joke();
        articles.append(&mut desk.articles);
    }
    Ok(articles)
}

/// A match with a winner.
struct Won<'a> {
    due: &'a DueMatch,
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
            winner,
            loser,
            games,
            chance,
        })
    }
}

/// Whether the user's team plays in the same tournament.
fn is_league_of(save: &mut dyn Save, team: &TeamId, result: &Won<'_>) -> Result<bool, BrokenSave> {
    let kept = save.tournament(&result.due.id.tournament)?;
    Ok(kept.is_some_and(|kept| kept.tournament.teams.as_slice().contains(team)))
}

fn tone(save: &mut dyn Save, team: &TeamId, result: &Won<'_>) -> Result<Tone, BrokenSave> {
    if result.loser != team {
        return Ok(Tone::Any);
    }
    let is_new = result.due.id.season == FIRST_SEASON;
    let is_harsh = is_new && save.effects()?.contains(&Effect::HarsherNews);
    Ok(if is_harsh { Tone::Harsh } else { Tone::Kind })
}

fn facts(
    save: &mut dyn Save,
    result: &Won<'_>,
    today: &[DayResult],
) -> Result<MatchFacts, BrokenSave> {
    Ok(MatchFacts {
        chance: result.chance,
        best_of: result.due.game.best_of,
        lost_games: result.games.1,
        winner_streak: streak(save, result.winner, true)?,
        loser_streak: streak(save, result.loser, false)?,
        is_leader: is_leader(save, result, today)?,
    })
}

/// How many matches in a row a team has won, or lost. The save doesn't have
/// today's, which is one more.
fn streak(save: &mut dyn Save, team: &TeamId, has_won: bool) -> Result<u32, BrokenSave> {
    let before = save.last_results(team, LONGEST_STREAK)?;
    let in_a_row = before.iter().take_while(|(game, score)| {
        let (first, second) = score.games();
        let is_first = game.teams.0 == *team;
        (first.cmp(&second).is_gt() == is_first) == has_won
    });
    Ok(in_a_row.fold(1, |count, _| count + 1))
}

/// Whether the winner is first in the table of its stage, after all of today's
/// matches.
fn is_leader(
    save: &mut dyn Save,
    result: &Won<'_>,
    today: &[DayResult],
) -> Result<bool, BrokenSave> {
    let id = &result.due.id;
    let Some(kept) = save.tournament(&id.tournament)? else {
        return Ok(false);
    };
    let split = kept.tournament.splits.get(&id.split);
    let stage = split.and_then(|split| split.stages.all().get(&id.stage));
    let Some(Play::RoundRobin(round_robin)) = stage.map(|stage| &stage.play) else {
        return Ok(false);
    };
    let mut matches = save.matches(&id.tournament, &id.split)?;
    matches.retain(|one| one.stage == id.stage);
    for DayResult { due, score, .. } in today {
        let other = &due.id;
        if (&other.tournament, &other.split, &other.stage) != (&id.tournament, &id.split, &id.stage)
        {
            continue;
        }
        // The save doesn't have the deciding games of today.
        matches.retain(|one| one.number != other.number);
        matches.push(KeptMatch {
            stage: other.stage.clone(),
            number: other.number,
            game: due.game.clone(),
            score: Some(*score),
        });
    }
    matches.sort_by_key(|one| one.number);
    let own: Vec<&KeptMatch> = matches.iter().collect();
    let table = draw::table(round_robin, kept.tournament.teams.as_slice(), &own);
    let leads = |line: &Standing| line.team == *result.winner && line.won.len() >= LEADS_AFTER;
    Ok(table.first().is_some_and(leads))
}

/// Writes the articles of a day. Those of the same day also take turns.
struct Desk {
    today: Date,
    random: ChaCha8Rng,
    choices: NewsChoices,
    articles: Vec<Article>,
}

impl Desk {
    fn open(save: &mut dyn Save, today: Date, label: &str) -> Result<Self, BrokenSave> {
        Ok(Self {
            today,
            random: stream(save.seed()?, &format!("{label}:{today}")),
            choices: save.news_choices()?,
            articles: Vec::new(),
        })
    }

    /// Writes about a match, if a story fits it.
    fn write(&mut self, result: &Won<'_>, facts: &MatchFacts, tone: Tone) {
        let stories = candidates(&self.choices.stories);
        let Some((story, event)) = story_about(stories, facts, tone, &mut self.random) else {
            return;
        };
        let about = AboutMatch {
            tournament: result.due.id.tournament.clone(),
            winner: result.winner.clone(),
            loser: result.loser.clone(),
            games: result.games,
            is_winner_second: result.winner == &result.due.game.teams.1,
            streak: facts.streak(event),
        };
        let story = story.clone();
        self.print(story, Some(about));
    }

    /// Writes satire, if the world has any.
    fn joke(&mut self) {
        let stories = candidates(&self.choices.stories);
        if let Some(story) = satire(stories, &mut self.random).cloned() {
            self.print(story, None);
        }
    }

    fn print(&mut self, story: StoryId, about: Option<AboutMatch>) {
        let NewsChoices {
            stories,
            scenes,
            last_article,
        } = &mut self.choices;
        *last_article += 1;
        let used = Some(*last_article);
        let Some((occasion, last_used)) = stories.get_mut(&story) else {
            return;
        };
        *last_used = used;
        let scene = scene_for(candidates(scenes), *occasion, &mut self.random).cloned();
        if let Some((_, last_used)) = scene.as_ref().and_then(|scene| scenes.get_mut(scene)) {
            *last_used = used;
        }
        self.articles.push(Article {
            day: self.today,
            story,
            scene,
            about,
        });
    }
}

fn candidates<K, T: Copy>(
    things: &BTreeMap<K, (T, Option<u32>)>,
) -> impl Iterator<Item = Candidate<&K, T>> {
    things.iter().map(|(id, (thing, last_used))| Candidate {
        id,
        thing: *thing,
        last_used: *last_used,
    })
}

#[cfg(test)]
mod tests;
