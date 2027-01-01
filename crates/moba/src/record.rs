// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a game leaves behind, for everyone who talks about it later.

use domain::{Mark, PlayerId};

/// What happened in one game. The teams are in the order of the match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameRecord {
    /// How long it took.
    pub minutes: u32,
    /// Whether the team that the match lists first won.
    pub has_first_won: bool,
    /// What each team did.
    pub teams: (TeamRecord, TeamRecord),
    /// The decision that lost a game which its team was winning.
    pub bad_call: Option<BadCall>,
}

/// What a team did in a game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamRecord {
    /// The most gold that it was ever ahead by.
    pub lead: u32,
    /// Its players, in the order of the roles.
    pub players: Vec<PlayerRecord>,
}

/// What a player did in a game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerRecord {
    /// Who it was.
    pub player: PlayerId,
    /// How many opponents they killed.
    pub kills: u32,
    /// How many times they died.
    pub deaths: u32,
    /// How many kills of the others they helped with.
    pub assists: u32,
    /// The most kills they got in a row, from 2 to 5. Nothing means no double kill.
    pub multi_kill: Option<u32>,
    /// How well they did.
    pub mark: Mark,
}

/// A decision of the losing team, while it was ahead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadCall {
    /// When it was.
    pub minute: u32,
    /// What the team tried.
    pub plan: Plan,
    /// How much gold it cost.
    pub gold: u32,
}

/// What a team can try.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Plan {
    /// To take an objective of the map.
    Objective,
    /// To start a fight.
    Fight,
    /// To end the game.
    Base,
}

impl Plan {
    /// Every plan, in order.
    pub const ALL: [Self; 3] = [Self::Objective, Self::Fight, Self::Base];
}

impl GameRecord {
    /// The kills of both teams together.
    #[must_use]
    pub fn kills(&self) -> u32 {
        self.teams.0.kills() + self.teams.1.kills()
    }
}

impl TeamRecord {
    /// The kills of all its players.
    #[must_use]
    pub fn kills(&self) -> u32 {
        self.players.iter().map(|player| player.kills).sum()
    }

    /// The deaths of all its players.
    #[must_use]
    pub fn deaths(&self) -> u32 {
        self.players.iter().map(|player| player.deaths).sum()
    }
}
