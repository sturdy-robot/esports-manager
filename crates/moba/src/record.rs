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
    /// When it was the furthest ahead in gold, if it ever was.
    pub lead: Option<Lead>,
    /// Its players, in the order of the roles.
    pub players: Vec<PlayerRecord>,
}

/// A team being ahead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lead {
    /// By how much gold.
    pub gold: u32,
    /// When it was.
    pub minute: u32,
}

/// What a player did in a game, or in all games of a match.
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
    pub attempt: Attempt,
    /// How much gold it cost.
    pub gold: u32,
}

/// What a team can try.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Attempt {
    /// To take an objective of the map.
    Objective,
    /// To start a fight.
    Fight,
    /// To end the game.
    Base,
}

impl Attempt {
    /// Every one, in order.
    pub const ALL: [Self; 3] = [Self::Objective, Self::Fight, Self::Base];
}

impl PlayerRecord {
    /// Adds up a whole match. The players who came in later are last.
    #[must_use]
    pub fn of_match<'a>(teams: impl IntoIterator<Item = &'a TeamRecord>) -> Vec<Self> {
        let mut all: Vec<(Self, Vec<Mark>)> = Vec::new();
        for game in teams.into_iter().flat_map(|team| &team.players) {
            if let Some((sum, marks)) = all.iter_mut().find(|(sum, _)| sum.player == game.player) {
                sum.kills += game.kills;
                sum.deaths += game.deaths;
                sum.assists += game.assists;
                sum.multi_kill = sum.multi_kill.max(game.multi_kill);
                marks.push(game.mark);
            } else {
                all.push((game.clone(), vec![game.mark]));
            }
        }
        let close = |(sum, marks): (Self, Vec<Mark>)| Self {
            mark: Mark::average(&marks).unwrap_or(sum.mark),
            ..sum
        };
        all.into_iter().map(close).collect()
    }

    /// Who did best. Between equal marks, the kills, deaths and assists decide.
    #[must_use]
    pub fn best(players: &[Self]) -> Option<&Self> {
        players.iter().max_by_key(|one| one.worth())
    }

    /// Who did worst, by the same rule.
    #[must_use]
    pub fn worst(players: &[Self]) -> Option<&Self> {
        players.iter().min_by_key(|one| one.worth())
    }

    fn worth(&self) -> (Mark, i64, u32) {
        let good = i64::from(self.kills) + i64::from(self.assists);
        (self.mark, good - i64::from(self.deaths), self.kills)
    }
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

#[cfg(test)]
mod tests {
    use super::{PlayerRecord, TeamRecord};
    use domain::Mark;

    fn line(id: &str, numbers: (u32, u32, u32), mark: Mark) -> PlayerRecord {
        PlayerRecord {
            player: id.parse().unwrap(),
            kills: numbers.0,
            deaths: numbers.1,
            assists: numbers.2,
            multi_kill: (numbers.0 > 1).then_some(numbers.0),
            mark,
        }
    }

    const fn team(players: Vec<PlayerRecord>) -> TeamRecord {
        TeamRecord {
            lead: None,
            players,
        }
    }

    #[test]
    fn a_match_adds_up_its_games() {
        let games = [
            team(vec![
                line("player:a", (3, 1, 4), Mark::Excellent),
                line("player:b", (0, 2, 5), Mark::Bad),
            ]),
            team(vec![
                line("player:c", (1, 0, 2), Mark::Good),
                line("player:a", (2, 5, 1), Mark::Good),
            ]),
        ];
        let sum = PlayerRecord {
            multi_kill: Some(3),
            ..line("player:a", (5, 6, 5), Mark::Awesome)
        };
        let expected = [
            sum,
            line("player:b", (0, 2, 5), Mark::Bad),
            line("player:c", (1, 0, 2), Mark::Good),
        ];
        assert_eq!(PlayerRecord::of_match(&games), expected);
        assert_eq!(PlayerRecord::of_match([]), []);
    }

    // spec: MTCH-013
    #[test]
    fn the_numbers_decide_between_equal_marks() {
        let players = [
            line("player:a", (9, 0, 9), Mark::Good),
            line("player:b", (2, 3, 6), Mark::Awesome),
            line("player:c", (3, 2, 5), Mark::Awesome),
            line("player:d", (1, 2, 7), Mark::Awesome),
            line("player:e", (0, 2, 7), Mark::Good),
        ];
        let name = |one: Option<&PlayerRecord>| one.unwrap().player.to_string();
        assert_eq!(name(PlayerRecord::best(&players)), "player:c");
        assert_eq!(name(PlayerRecord::worst(&players)), "player:e");
        assert_eq!(PlayerRecord::best(&[]), None);
        // An assist is worth as much as a kill.
        let players = [
            line("player:a", (1, 0, 5), Mark::Good),
            line("player:b", (2, 0, 3), Mark::Good),
        ];
        assert_eq!(name(PlayerRecord::best(&players)), "player:a");
        assert_eq!(PlayerRecord::worst(&[]), None);
    }

    #[test]
    fn a_team_adds_up_its_players() {
        let team = team(vec![
            line("player:a", (3, 1, 4), Mark::Good),
            line("player:b", (1, 5, 5), Mark::Good),
        ]);
        assert_eq!((team.kills(), team.deaths()), (4, 6));
        let game = super::GameRecord {
            minutes: 30,
            has_first_won: true,
            teams: (team.clone(), team),
            bad_call: None,
        };
        assert_eq!(game.kills(), 8);
    }
}
