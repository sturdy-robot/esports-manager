// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Players who provoke a rival, before a match or after winning one.

mod coach;
mod league;
mod motivation;
mod played;
mod rivals;

use domain::{Date, Moment, PlayerId, QuoteId, Reaction, Stand, TeamId};

use self::league::League;
use crate::feelings::Feelings;
use crate::random::stream;
use crate::results::DayResult;
use crate::{Article, BrokenSave, MatchId, Save, newsroom};

pub(crate) use self::coach::{NextMeeting, OpenTaunt, Side, open_taunt, talks_left};
pub use self::coach::{stand_by, talk_about};
pub(crate) use self::league::finals_won;
pub(crate) use self::motivation::Provoked;
pub(crate) use self::rivals::Provocation;

/// A player who provoked a rival.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AboutTaunt {
    /// The match that it came before, or after.
    pub of_match: MatchId,
    /// Which of the two.
    pub moment: Moment,
    /// Who provoked the other one, and their team.
    pub talker: (PlayerId, TeamId),
    /// The one they face in that match, and their team.
    pub rival: (PlayerId, TeamId),
    /// Whether it was about the whole other team.
    pub is_about_team: bool,
    /// Whether the match lists the talker's team second, so a picture has it on the
    /// right.
    pub is_talker_second: bool,
    /// How the rival took it. A whole team wants to win even more.
    pub reaction: Reaction,
}

impl AboutTaunt {
    /// Whether someone did it before this match.
    pub(crate) fn is_before(&self, game: &MatchId) -> bool {
        self.moment == Moment::BeforeMatch && self.of_match == *game
    }
}

/// A provocation in a save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptTaunt {
    /// The number of its article.
    pub article: u32,
    /// The day of the article.
    pub day: Date,
    /// Who provoked whom.
    pub about: AboutTaunt,
    /// What they said.
    pub said: QuoteId,
    /// What the coach did about it, if they did something.
    pub response: Option<Response>,
}

/// What the coach did about a provocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Response {
    /// The day they did it.
    pub day: Date,
    /// What they did.
    pub action: Action,
}

/// What a coach can do about a provocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// They talked to their player, who was the target. This is the number of the
    /// talk.
    Talk(u32),
    /// They said what they think of it to their player, who did it.
    Stand(Stand),
}

/// What players say about their rivals at the end of a day: at most one thing in
/// each league of the user's team. Each one is an article, so nobody says anything
/// that no portal has words for.
pub(crate) fn at_night(
    save: &mut dyn Save,
    today: Date,
    results: &[DayResult],
    feelings: &mut Feelings,
) -> Result<Vec<Article>, BrokenSave> {
    let team = save.now()?.team;
    let seed = save.seed()?;
    let mut articles = Vec::new();
    for (id, kept) in save.tournaments()? {
        if !kept.tournament.teams.as_slice().contains(&team) {
            continue;
        }
        let league = League::read(save, (&id, &kept), today, results)?;
        let mut random = stream(seed, &format!("taunt:{id}:{today}"));
        let Some(duel) = league.someone_talks(save, (today, results), &mut random)? else {
            continue;
        };
        // Another stream, so a new excerpt never changes how anyone feels.
        let mut moods = stream(seed, &format!("reaction:{id}:{today}"));
        let provocation = duel.provoke(&mut moods);
        let Some(article) = newsroom::about_taunt(save, today, &provocation, random)? else {
            continue;
        };
        let AboutTaunt {
            rival: (rival, _),
            reaction,
            ..
        } = &provocation.about;
        feelings.after_taunt(rival, *reaction, &mut moods);
        articles.push(article);
    }
    Ok(articles)
}

#[cfg(test)]
mod tests;
