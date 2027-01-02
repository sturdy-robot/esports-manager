// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Players who provoke a rival before a match.

mod league;
mod motivation;
mod rivals;

use domain::{Date, PlayerId, Reaction, TeamId};

use self::league::League;
use crate::feelings::Feelings;
use crate::random::stream;
use crate::results::DayResult;
use crate::{Article, BrokenSave, MatchId, Save, newsroom};

pub(crate) use self::motivation::Provoked;
pub(crate) use self::rivals::Provocation;

/// A player who provoked a rival before a match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AboutTaunt {
    /// The match.
    pub next: MatchId,
    /// Who provoked the other one, and their team.
    pub talker: (PlayerId, TeamId),
    /// The one they play against in that match, and their team.
    pub rival: (PlayerId, TeamId),
    /// Whether it was about the whole other team.
    pub is_about_team: bool,
    /// Whether the match lists the talker's team second, so a picture has it on the
    /// right.
    pub is_talker_second: bool,
    /// How the rival took it. A whole team wants to win even more.
    pub reaction: Reaction,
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
        let Some(duel) = league.someone_talks(save, today, &mut random)? else {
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
