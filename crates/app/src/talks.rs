// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Players who ask the coach for a talk, and how those talks end.

#[cfg(test)]
mod tests;

use domain::{
    Approach, Date, Day, Effect, Listener, Match, Outcome, PlayerId, Score, TeamId, Topic,
    days_later,
};
use rand::seq::IndexedRandom;
use rand_chacha::ChaCha8Rng;

use crate::feelings::Feelings;
use crate::random::stream;
use crate::{BrokenSave, GenreContent, NotMoved, Save, Step, Timeline};

/// How many days the coach has to answer. The day it arrives counts.
const DAYS_TO_ANSWER: u8 = 3;
/// At most one player asks in this many days.
const DAYS_BETWEEN: u8 = 7;
/// The losses in a row that make someone ask.
const STREAK: u8 = 3;
/// How much better a beaten team is, at least, for a surprise.
const SURPRISE: u32 = 5;
/// The talks that go better for a coach with [`Effect::BetterFirstTalks`].
const FIRST_TALKS: usize = 3;

/// A talk between the coach and a player. Most of them start with the player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Talk {
    /// Who the coach talks to.
    pub player: PlayerId,
    /// What it is about.
    pub topic: Topic,
    /// The other team of the last match.
    pub rival: TeamId,
    /// The day it was asked for.
    pub asked: Date,
}

/// How a talk ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ending {
    /// The day it ended.
    pub day: Date,
    /// What the coach did. Nothing means that they never answered.
    pub approach: Option<Approach>,
    /// What came of it.
    pub outcome: Outcome,
}

/// A talk in a save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptTalk {
    /// Its place among all talks. The first one is 1.
    pub number: u32,
    /// Who asked, and about what.
    pub talk: Talk,
    /// How it ended, if it did.
    pub ending: Option<Ending>,
}

impl Talk {
    /// The last day on which the coach can answer.
    pub(crate) fn last_day(&self) -> Date {
        days_later(self.asked, DAYS_TO_ANSWER - 1)
    }
}

/// Answers a player. If the talk already ended, this does nothing, so an answer
/// counts once.
///
/// # Errors
///
/// Returns the reason if the answer wasn't kept.
pub fn answer(career: &impl Timeline, number: u32, approach: Approach) -> Result<(), NotMoved> {
    career.advance(&mut |save| {
        let talks = save.talks()?;
        let is_open = |kept: &&KeptTalk| kept.number == number && kept.ending.is_none();
        let Some(KeptTalk { talk, .. }) = talks.iter().find(is_open) else {
            return Ok(None);
        };
        let today = save.now()?.today;
        let mut feelings = Feelings::read(save)?;
        let ending = hold(save, (number, talk), approach, &mut feelings)?;
        Ok(Some(Step {
            endings: vec![(number, ending)],
            ..feelings.step(today)
        }))
    })
}

/// How a talk goes today, and what it changes.
pub(crate) fn hold(
    save: &mut dyn Save,
    (number, talk): (u32, &Talk),
    approach: Approach,
    feelings: &mut Feelings,
) -> Result<Ending, BrokenSave> {
    let listener = Listener {
        personality: save.personality(&talk.player)?,
        trust: feelings.trust_of(&talk.player),
    };
    let is_better = answered(&save.talks()?) < FIRST_TALKS
        && save.effects()?.contains(&Effect::BetterFirstTalks);
    let mut random = how_it_goes(save, number)?;
    // The day comes first, so it is the same whatever the coach answers.
    let day = Day::draw(&mut random);
    let outcome = approach.outcome(talk.topic, listener, is_better, day);
    feelings.after_talk(&talk.player, outcome, &mut random);
    Ok(Ending {
        day: save.now()?.today,
        approach: Some(approach),
        outcome,
    })
}

fn answered(talks: &[KeptTalk]) -> usize {
    let is_answered = |kept: &&KeptTalk| kept.ending.is_some_and(|end| end.approach.is_some());
    talks.iter().filter(is_answered).count()
}

/// The open talks whose last day this is.
pub(crate) fn last_chances(save: &mut dyn Save, today: Date) -> Result<Vec<KeptTalk>, BrokenSave> {
    let mut talks = open_talks(save)?;
    talks.retain(|kept| kept.talk.last_day() <= today);
    Ok(talks)
}

/// The talks that the inbox shows as open. Someone who left the team waits for
/// nobody, so they can't hold time either.
fn open_talks(save: &mut dyn Save) -> Result<Vec<KeptTalk>, BrokenSave> {
    let mut talks = save.talks()?;
    talks.retain(|kept| kept.ending.is_none());
    if !talks.is_empty() {
        let team = save.now()?.team;
        let GenreContent::Moba(content) = save.players_of(&team)?;
        talks.retain(|kept| content.players.contains_key(&kept.talk.player));
    }
    Ok(talks)
}

/// Whether someone asked today, or waits for an answer until tonight.
pub(crate) fn someone_waits(save: &mut dyn Save, today: Date) -> Result<bool, BrokenSave> {
    let talks = open_talks(save)?;
    Ok(talks
        .iter()
        .any(|KeptTalk { talk, .. }| talk.asked == today || talk.last_day() <= today))
}

/// The talks that end tonight because the coach never answered.
pub(crate) fn leave_unanswered(
    save: &mut dyn Save,
    today: Date,
    feelings: &mut Feelings,
) -> Result<Vec<(u32, Ending)>, BrokenSave> {
    let left = last_chances(save, today)?;
    left.into_iter()
        .map(|KeptTalk { number, talk, .. }| {
            let outcome = Outcome::Ignored;
            feelings.after_talk(&talk.player, outcome, &mut how_it_goes(save, number)?);
            let ending = Ending {
                day: today,
                approach: None,
                outcome,
            };
            Ok((number, ending))
        })
        .collect()
}

/// The random numbers of how one talk goes.
fn how_it_goes(save: &mut dyn Save, number: u32) -> Result<ChaCha8Rng, BrokenSave> {
    Ok(stream(save.seed()?, &format!("answer:{number}")))
}

/// Who asks for a talk on the morning after this day, if anyone does.
pub(crate) fn who_asks(
    save: &mut dyn Save,
    today: Date,
    tomorrow: Date,
) -> Result<Option<Talk>, BrokenSave> {
    let team = save.now()?.team;
    let Some((topic, rival)) = reason(save, &team, today)? else {
        return Ok(None);
    };
    let is_recent = |kept: &KeptTalk| {
        // The coach's own talks don't count.
        !kept.talk.topic.is_up_to_coach() && days_later(kept.talk.asked, DAYS_BETWEEN) > tomorrow
    };
    if save.talks()?.iter().any(is_recent) {
        return Ok(None);
    }
    let GenreContent::Moba(content) = save.players_of(&team)?;
    let line_up = content.best_line_up(&team);
    let mut random = stream(save.seed()?, &format!("talk:{tomorrow}"));
    let who = line_up.starters.choose(&mut random);
    Ok(who.map(|member| Talk {
        player: member.id.clone(),
        topic,
        rival,
        asked: tomorrow,
    }))
}

/// Why someone would want to talk after today's match.
fn reason(
    save: &mut dyn Save,
    team: &TeamId,
    today: Date,
) -> Result<Option<(Topic, TeamId)>, BrokenSave> {
    let results = save.last_results(team, STREAK)?;
    let Some(last) = results.first().filter(|(game, _)| game.date == today) else {
        return Ok(None);
    };
    let has_won = |(game, score): &(Match, Score)| {
        let (first, second) = score.games();
        let ours = if game.teams.0 == *team { first } else { second };
        ours == first.max(second)
    };
    let (first, second) = last.0.teams.clone();
    let rival = if first == *team { second } else { first };
    if has_won(last) {
        let is_surprise = ovr(save, &rival)? >= ovr(save, team)? + SURPRISE;
        return Ok(is_surprise.then_some((Topic::SurpriseWin, rival)));
    }
    let is_streak = results.len() == usize::from(STREAK) && !results.iter().any(has_won);
    Ok(is_streak.then_some((Topic::LosingStreak, rival)))
}

fn ovr(save: &mut dyn Save, team: &TeamId) -> Result<u32, BrokenSave> {
    let GenreContent::Moba(content) = save.players_of(team)?;
    Ok(content.best_line_up(team).ovr().unwrap_or(0))
}
