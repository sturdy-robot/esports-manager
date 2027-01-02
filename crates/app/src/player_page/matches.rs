// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::PlayerId;
use moba::{GameRecord, PlayerRecord};
use serde::Serialize;
use specta::Type;

use crate::career::KnownTeams;
use crate::{BrokenSave, GameRecords, Mark, PlayerForm, Save, TeamSummary};

/// A match in which a player took part.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct PlayerMatch {
    /// The day, such as `2027-01-31`.
    pub day: String,
    /// The other team.
    pub rival: TeamSummary,
    /// How many games each team won, the player's own first.
    pub score: (u8, u8),
    /// How many opponents they killed, in all games.
    pub kills: u32,
    /// How many times they died.
    pub deaths: u32,
    /// How many kills of the others they helped with.
    pub assists: u32,
    /// How well they did.
    pub mark: Mark,
}

/// Several matches together.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Type)]
pub struct MatchTotals {
    /// How many matches they played.
    pub played: u32,
    /// How many of them their team won.
    pub won: u32,
    /// How many games their team won and lost in them.
    pub games: (u32, u32),
}

/// What the kept matches say about a player.
pub(super) struct History {
    pub(super) matches: Vec<PlayerMatch>,
    pub(super) totals: MatchTotals,
    pub(super) form: Option<PlayerForm>,
}

/// Every match of a player. The newest comes first.
pub(super) fn of(
    save: &mut impl Save,
    player: &PlayerId,
    teams: &mut KnownTeams,
) -> Result<History, BrokenSave> {
    let mut matches = Vec::new();
    let mut totals = MatchTotals::default();
    let mut marks = Vec::new();
    for (id, game, score) in save.matches_of(player)? {
        let GameRecords::Moba(games) = save.games(&id)?;
        let Some((is_first, record)) = record_of(&games, player) else {
            continue;
        };
        let (first, second) = score.games();
        let (rival, score) = if is_first {
            (&game.teams.1, (first, second))
        } else {
            (&game.teams.0, (second, first))
        };
        totals.played += 1;
        totals.won += u32::from(score.0.cmp(&score.1).is_gt());
        totals.games.0 += u32::from(score.0);
        totals.games.1 += u32::from(score.1);
        marks.push(record.mark);
        matches.push(PlayerMatch {
            day: game.date.to_string(),
            rival: teams.summary(save, rival)?,
            score,
            kills: record.kills,
            deaths: record.deaths,
            assists: record.assists,
            mark: record.mark.into(),
        });
    }
    Ok(History {
        matches,
        totals,
        form: domain::PlayerForm::after(&marks).map(PlayerForm::from),
    })
}

/// What a player did in a whole match, and whether their team is the one that the
/// match lists first.
fn record_of(games: &[GameRecord], player: &PlayerId) -> Option<(bool, PlayerRecord)> {
    let first = PlayerRecord::of_match(games.iter().map(|game| &game.teams.0));
    let second = PlayerRecord::of_match(games.iter().map(|game| &game.teams.1));
    let all = first.into_iter().map(|one| (true, one));
    let mut all = all.chain(second.into_iter().map(|one| (false, one)));
    all.find(|(_, one)| one.player == *player)
}
