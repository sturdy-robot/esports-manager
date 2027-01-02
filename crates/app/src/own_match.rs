// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The matches of the user's own team.

use std::collections::BTreeSet;

use domain::{Effect, TeamId};
use moba::Member;
use serde::Serialize;
use specta::Type;

use crate::bracket::{BracketMatchView, BracketOutcome, BracketView, RoundName};
use crate::image::addresses;
use crate::own_page::match_page;
use crate::round_robin::LAST;
use crate::{
    BrokenSave, GenreContent, HiddenOvr, KeptMatch, Now, OvrRange, Pictures, RoleSummary,
    RoundRobinView, Save, TableLine, TeamSummary, TournamentPage, TournamentSummary,
};

/// A match of the user's team.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct OwnMatch {
    /// Where it counts.
    pub tournament: TournamentSummary,
    /// Which match of the tournament it is.
    pub round: MatchRound,
    /// The day, such as `2027-01-31`.
    pub day: String,
    /// The hour it starts, such as 13.
    pub hour: u8,
    /// How long it is.
    pub best_of: u8,
    /// The user's team.
    pub us: MatchSide,
    /// The other team.
    pub them: MatchSide,
    /// How many games each won, the user's team first, if it is over.
    pub score: Option<(u8, u8)>,
}

/// What people call a match.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MatchRound {
    /// A match of a round robin.
    MatchDay {
        /// Which day it is, from 1.
        number: u32,
    },
    /// A single game that decides a tie.
    Deciding,
    /// A match of a bracket.
    Bracket {
        /// What people call the stage.
        stage: String,
        /// What people call the match.
        round: RoundName,
    },
}

/// What comes next for the user's team after a match of a bracket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AfterMatch {
    /// It plays another match of the bracket.
    PlaysOn {
        /// What people call that match.
        round: RoundName,
        /// The day, such as `2027-02-14`.
        day: String,
    },
    /// It has a place in a later stage.
    GoesOn {
        /// What people call that stage.
        stage: String,
    },
    /// It has won the split.
    Champion,
    /// It doesn't play again in this split.
    Out,
}

/// A team in a match, and how it is doing in the tournament.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct MatchSide {
    /// The team.
    pub team: TeamSummary,
    /// Its place in the last table. Before the first match, it has none.
    pub place: Option<u32>,
    /// How many matches it won.
    pub won: u32,
    /// How many matches it lost.
    pub lost: u32,
    /// Whether it won each of its last five matches, from the oldest.
    pub last: Vec<bool>,
}

/// Today's match of the user's team, before or after it is played.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct MatchToday {
    /// The match, with each team as it is now.
    pub game: OwnMatch,
    /// The place of the user's team when the day started. A second match of the
    /// day has none, because the first one has already changed it.
    pub place_before: Option<u32>,
    /// What comes next after a match of a bracket, if it is over.
    pub after: Option<AfterMatch>,
    /// The other team's starters, in the order of the roles.
    pub rivals: Vec<Rival>,
}

/// A player of another team.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct Rival {
    /// Their id, such as `player:pavio`.
    pub id: String,
    /// The name everyone knows them by.
    pub nickname: String,
    /// The role they play.
    pub role: RoleSummary,
    /// How good they may be, as far as the user knows.
    pub ovr: OvrRange,
}

/// Shows the first match that the user's team still has to play, if its
/// calendar has one.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn next_match(save: &mut impl Save) -> Result<Option<OwnMatch>, BrokenSave> {
    let is_ahead = |one: &KeptMatch| one.score.is_none();
    let Some(page) = match_page(save, is_ahead, None)? else {
        return Ok(None);
    };
    let next = own_games(&page).into_iter().find(|one| one.score.is_none());
    Ok(next.and_then(|one| OwnMatch::new(&page, &one)))
}

/// Shows today's matches of the user's team, in order. There is a second one if
/// a tie has to be decided.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn matches_today(save: &mut impl Save) -> Result<Vec<MatchToday>, BrokenSave> {
    let Now { today, .. } = save.now()?;
    let games = games_today(save)?;
    if games.is_empty() {
        return Ok(Vec::new());
    }
    let morning = match_page(save, |one| one.game.date == today, Some(today))?;
    let place_before = morning.and_then(|page| page.own_place());
    let mut all = Vec::new();
    for (game, after, them) in games {
        all.push(MatchToday {
            game,
            place_before: if all.is_empty() { place_before } else { None },
            after,
            rivals: rivals(save, &them)?,
        });
    }
    Ok(all)
}

/// The pictures of the players that the user's team meets today.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn rival_pictures(save: &mut impl Save) -> Result<Pictures, BrokenSave> {
    let mut all = Pictures::new();
    for (_, _, them) in games_today(save)? {
        all.extend(addresses(&save.pictures_of(&them)?));
    }
    Ok(all)
}

/// A match of today, what comes after it, and the id of the other team.
type Today = (OwnMatch, Option<AfterMatch>, TeamId);

fn games_today(save: &mut impl Save) -> Result<Vec<Today>, BrokenSave> {
    let Now { today, .. } = save.now()?;
    let Some(page) = match_page(save, |one| one.game.date == today, None)? else {
        return Ok(Vec::new());
    };
    let today = today.to_string();
    let games = own_games(&page).into_iter().filter(|one| one.day == today);
    let game = |one: OwnGame<'_>| {
        let game = OwnMatch::new(&page, &one)?;
        let them = game.them.team.id.parse().ok()?;
        Some((game, one.after(&page.yours), them))
    };
    Ok(games.filter_map(game).collect())
}

fn rivals(save: &mut impl Save, team: &TeamId) -> Result<Vec<Rival>, BrokenSave> {
    let effects = save.effects()?;
    let GenreContent::Moba(content) = save.players_of(team)?;
    let line_up = content.best_line_up(team);
    Ok(line_up
        .starters
        .iter()
        .map(|member| rival(member, &effects))
        .collect())
}

fn rival(member: &Member<'_>, effects: &BTreeSet<Effect>) -> Rival {
    let id = member.id.to_string();
    Rival {
        ovr: HiddenOvr::new(member.ovr, &id).known_with(effects),
        id,
        nickname: member.player.person.nickname.to_string(),
        role: RoleSummary::new(member),
    }
}

/// A match of the user's team, in whichever stage it is.
struct OwnGame<'a> {
    round: MatchRound,
    day: &'a str,
    hour: u8,
    best_of: u8,
    teams: (&'a str, &'a str),
    score: Option<(u8, u8)>,
    /// The bracket that it is part of, and its place there.
    bracket: Option<(&'a BracketView, &'a BracketMatchView)>,
}

/// Every match of the user's team whose teams are known, in order.
fn own_games(page: &TournamentPage) -> Vec<OwnGame<'_>> {
    let games = page.stages.iter().flat_map(|stage| {
        let table = stage.round_robin.iter().flat_map(of_table);
        let bracket = stage.bracket.iter();
        table.chain(bracket.flat_map(|bracket| of_bracket(&stage.name, bracket)))
    });
    let is_ours = |one: &OwnGame<'_>| one.teams.0 == page.yours || one.teams.1 == page.yours;
    games.filter(is_ours).collect()
}

fn of_table(round: &RoundRobinView) -> impl Iterator<Item = OwnGame<'_>> {
    let days = round.days.iter();
    let games = days.flat_map(|day| day.matches.iter().map(move |game| (day, game)));
    games.map(|(day, game)| {
        let (name, best_of) = if game.is_deciding {
            (MatchRound::Deciding, 1)
        } else {
            (MatchRound::MatchDay { number: day.number }, round.best_of)
        };
        OwnGame {
            round: name,
            day: &day.day,
            hour: game.hour,
            best_of,
            teams: (&game.first, &game.second),
            score: game.score,
            bracket: None,
        }
    })
}

fn of_bracket<'a>(stage: &'a str, bracket: &'a BracketView) -> impl Iterator<Item = OwnGame<'a>> {
    bracket.matches.iter().filter_map(move |one| {
        Some(OwnGame {
            round: MatchRound::Bracket {
                stage: stage.to_owned(),
                round: one.round,
            },
            day: &one.day,
            hour: one.hour,
            best_of: one.best_of,
            teams: (one.first.team.as_deref()?, one.second.team.as_deref()?),
            score: one.score,
            bracket: Some((bracket, one)),
        })
    })
}

impl OwnGame<'_> {
    /// Whether this team won, if it is over.
    fn has_won(&self, team: &str) -> Option<bool> {
        let (first, second) = self.score?;
        Some(first.cmp(&second).is_gt() == (self.teams.0 == team))
    }

    /// What comes next for this team.
    fn after(&self, team: &str) -> Option<AfterMatch> {
        let (bracket, one) = self.bracket?;
        let outcome = if self.has_won(team)? {
            &one.winner
        } else {
            &one.loser
        };
        Some(match outcome {
            BracketOutcome::PlaysOn { of } => {
                let next = bracket.matches.get(usize::try_from(*of).ok()?)?;
                AfterMatch::PlaysOn {
                    round: next.round,
                    day: next.day.clone(),
                }
            }
            BracketOutcome::GoesOn { stage } => AfterMatch::GoesOn {
                stage: stage.clone(),
            },
            BracketOutcome::Champion => AfterMatch::Champion,
            BracketOutcome::Out => AfterMatch::Out,
        })
    }
}

impl OwnMatch {
    fn new(page: &TournamentPage, one: &OwnGame<'_>) -> Option<Self> {
        let (first, second) = one.teams;
        let is_first = first == page.yours;
        let (us, them, score) = if is_first {
            (first, second, one.score)
        } else {
            let swapped = one.score.map(|(first, second)| (second, first));
            (second, first, swapped)
        };
        Some(Self {
            tournament: page.tournament.clone(),
            round: one.round.clone(),
            day: one.day.to_owned(),
            hour: one.hour,
            best_of: one.best_of,
            us: MatchSide::new(page, us)?,
            them: MatchSide::new(page, them)?,
            score,
        })
    }
}

impl MatchSide {
    /// The place and the record come from the last table with a result. The last
    /// matches can also be from the brackets after it. Without a table, the record
    /// is from the brackets too.
    fn new(page: &TournamentPage, team: &str) -> Option<Self> {
        let brackets = page.stages.iter().filter_map(|stage| {
            let bracket = stage.bracket.as_ref()?;
            Some(of_bracket(&stage.name, bracket))
        });
        let results: Vec<bool> = brackets
            .flatten()
            .filter(|one| one.teams.0 == team || one.teams.1 == team)
            .filter_map(|one| one.has_won(team))
            .collect();
        let known = page.teams.get(team)?.clone();
        let Some((table, line)) = last_table(page, team) else {
            let won = results.iter().filter(|has_won| **has_won).count();
            return Some(Self {
                team: known,
                place: None,
                won: u32::try_from(won).ok()?,
                lost: u32::try_from(results.len() - won).ok()?,
                last: latest(results),
            });
        };
        let last = line.last.iter().copied().chain(results).collect();
        Some(Self {
            team: known,
            place: table.place(team),
            won: line.won,
            lost: line.lost,
            last: latest(last),
        })
    }
}

/// The last table with a result of this team, or else its first one.
fn last_table<'a>(
    page: &'a TournamentPage,
    team: &str,
) -> Option<(&'a RoundRobinView, &'a TableLine)> {
    let stages = page.stages.iter();
    let tables = stages.filter_map(|stage| stage.round_robin.as_ref());
    let with_it: Vec<_> = tables
        .filter_map(|table| Some((table, table.line(team)?)))
        .collect();
    let has_begun = with_it.iter().rev().find(|(_, line)| !line.last.is_empty());
    has_begun.or(with_it.first()).copied()
}

fn latest(results: Vec<bool>) -> Vec<bool> {
    let recent = results.len().saturating_sub(LAST);
    results.into_iter().skip(recent).collect()
}

#[cfg(test)]
mod tests;
