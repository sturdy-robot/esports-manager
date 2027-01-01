// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::cmp::Reverse;

use crate::{BestOf, TeamId};

/// How many games each team won in a match that is over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Score(u8, u8);

impl Score {
    /// Makes the score, or nothing if the match would go on or have ended sooner.
    #[must_use]
    pub fn new(best_of: BestOf, first: u8, second: u8) -> Option<Self> {
        let needed = best_of.games() / 2 + 1;
        let is_over = first.max(second) == needed && first.min(second) < needed;
        is_over.then_some(Self(first, second))
    }

    /// Plays games until a team has won enough of them. `first_wins` plays one,
    /// and says whether the team that comes first won it.
    #[must_use]
    pub fn play(best_of: BestOf, mut first_wins: impl FnMut() -> bool) -> Self {
        let (mut first, mut second) = (0, 0);
        loop {
            if let Some(score) = Self::new(best_of, first, second) {
                return score;
            }
            if first_wins() {
                first += 1;
            } else {
                second += 1;
            }
        }
    }

    /// The games of the team that comes first, and of the other one.
    #[must_use]
    pub const fn games(self) -> (u8, u8) {
        (self.0, self.1)
    }
}

/// A match that is over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Played {
    /// Who played. The first one comes first everywhere.
    pub teams: (TeamId, TeamId),
    /// How it ended.
    pub score: Score,
}

/// One line of a table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    /// The team.
    pub team: TeamId,
    /// Whether it won each of its matches, from the first to the last.
    pub won: Vec<bool>,
    /// How many games it won, less how many it lost.
    pub game_difference: i32,
}

impl Standing {
    /// How many matches it won.
    #[must_use]
    pub fn wins(&self) -> usize {
        self.won.iter().filter(|won| **won).count()
    }

    /// How many matches it lost.
    #[must_use]
    pub fn losses(&self) -> usize {
        self.won.len() - self.wins()
    }
}

/// Makes the table of a round robin, from the first place down.
///
/// More wins come first, and then fewer losses, because some teams may have
/// played more often. Between teams with the same record, the matches they
/// played against each other count, and then the difference in games. Teams that
/// are still tied stay in the order of `teams`, and need a deciding game if the
/// stage is over.
#[must_use]
pub fn standings(teams: &[TeamId], played: &[Played]) -> Vec<Standing> {
    levels(teams, played).concat()
}

/// The table in groups, from the first place down. Nothing separates the teams
/// of one group.
pub(super) fn levels(teams: &[TeamId], played: &[Played]) -> Vec<Vec<Standing>> {
    let mut table: Vec<Standing> = teams.iter().map(|team| standing(team, played)).collect();
    let record = |line: &Standing| (Reverse(line.wins()), line.losses());
    table.sort_by_key(record);
    table
        .chunk_by(|one, other| record(one) == record(other))
        .flat_map(|tied| untie(tied, played))
        .collect()
}

fn standing(team: &TeamId, played: &[Played]) -> Standing {
    let games = || played.iter().filter_map(|one| games_of(team, one));
    Standing {
        team: team.clone(),
        won: games()
            .map(|(own, other)| own.cmp(&other).is_gt())
            .collect(),
        game_difference: games()
            .map(|(own, other)| i32::from(own) - i32::from(other))
            .sum(),
    }
}

/// How many games a team won in a match, and how many the other one did.
fn games_of(team: &TeamId, played: &Played) -> Option<(u8, u8)> {
    let Played {
        teams: (first, second),
        score: Score(own, other),
    } = played;
    if team == first {
        Some((*own, *other))
    } else if team == second {
        Some((*other, *own))
    } else {
        None
    }
}

fn untie(tied: &[Standing], played: &[Played]) -> Vec<Vec<Standing>> {
    let is_tied = |team: &TeamId| tied.iter().any(|line| line.team == *team);
    let between: Vec<Played> = played
        .iter()
        .filter(|one| is_tied(&one.teams.0) && is_tied(&one.teams.1))
        .cloned()
        .collect();
    let rank = |line: &Standing| {
        let won = standing(&line.team, &between).wins();
        Reverse((won, line.game_difference))
    };
    let mut tied = tied.to_vec();
    tied.sort_by_cached_key(rank);
    tied.chunk_by(|one, other| rank(one) == rank(other))
        .map(<[Standing]>::to_vec)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Played, Score, standings};
    use crate::{BestOf, TeamId};

    fn team(name: &str) -> TeamId {
        format!("team:{name}").parse().unwrap()
    }

    fn score(best_of: i64, first: u8, second: u8) -> Option<Score> {
        Score::new(BestOf::new(best_of).unwrap(), first, second)
    }

    #[test]
    fn a_score_ends_its_match() {
        for (best_of, first, second) in [(1, 0, 1), (3, 2, 0), (3, 1, 2), (5, 3, 2)] {
            let games = score(best_of, first, second).map(Score::games);
            assert_eq!(games, Some((first, second)));
        }
        for (best_of, first, second) in [(1, 0, 0), (3, 1, 0), (3, 2, 2), (3, 3, 0), (5, 2, 1)] {
            assert_eq!(score(best_of, first, second), None);
        }
    }

    /// A match is written as `a 2-1 b`.
    fn table(teams: &str, played: &[&str]) -> Vec<String> {
        let teams: Vec<TeamId> = teams.split(' ').map(team).collect();
        let played: Vec<Played> = played
            .iter()
            .map(|text| {
                let [first, games, second] = text.split(' ').collect::<Vec<_>>()[..] else {
                    panic!("{text}");
                };
                let (own, other) = games.split_once('-').unwrap();
                Played {
                    teams: (team(first), team(second)),
                    score: score(3, own.parse().unwrap(), other.parse().unwrap()).unwrap(),
                }
            })
            .collect();
        let lines = standings(&teams, &played);
        lines
            .iter()
            .map(|line| {
                let name = line.team.to_string().replace("team:", "");
                let (wins, losses) = (line.wins(), line.losses());
                format!("{name} {wins}-{losses} {:+}", line.game_difference)
            })
            .collect()
    }

    #[test]
    fn a_match_ends_when_a_team_has_won_enough() {
        for (games, winners, expected) in [
            (1, "b", (0, 1)),
            (3, "aa", (2, 0)),
            (3, "abb", (1, 2)),
            (5, "ababa", (3, 2)),
        ] {
            let mut winners = winners.chars();
            let best_of = BestOf::new(games).unwrap();
            let score = Score::play(best_of, || winners.next().unwrap() == 'a');
            assert_eq!(score.games(), expected);
            assert_eq!(winners.next(), None);
        }
    }

    #[test]
    fn before_the_first_match_the_order_stays() {
        assert_eq!(table("b c a", &[]), ["b 0-0 +0", "c 0-0 +0", "a 0-0 +0"]);
    }

    #[test]
    fn more_wins_come_first() {
        let played = ["a 0-2 b", "c 1-2 b", "a 2-0 c"];
        assert_eq!(
            table("a b c", &played),
            ["b 2-0 +3", "a 1-1 +0", "c 0-2 -3"]
        );
    }

    #[test]
    fn fewer_losses_come_first_when_some_played_less() {
        let played = ["a 2-0 b", "c 2-0 a"];
        assert_eq!(
            table("a b c", &played),
            ["c 1-0 +2", "a 1-1 +0", "b 0-1 -2"]
        );
    }

    // spec: COMP-004
    #[test]
    fn a_match_between_two_tied_teams_counts_before_games() {
        let played = ["b 2-1 a", "a 2-0 c", "b 0-2 d", "a 2-0 d", "b 2-1 c"];
        let expected = ["b 2-1 +0", "a 2-1 +3", "d 1-1 +0", "c 0-2 -3"];
        assert_eq!(table("a b c d", &played), expected);
    }

    #[test]
    fn games_decide_when_the_tied_teams_beat_each_other() {
        let played = ["a 2-1 b", "b 2-1 c", "c 2-0 a"];
        let expected = ["c 1-1 +1", "b 1-1 +0", "a 1-1 -1"];
        assert_eq!(table("a b c", &played), expected);
    }

    #[test]
    fn a_team_knows_its_matches_in_order() {
        let teams = ["a", "b"].map(team);
        let played = [(1, 0), (0, 1), (1, 0)].map(|games| Played {
            teams: (team("a"), team("b")),
            score: score(1, games.0, games.1).unwrap(),
        });
        let lines = standings(&teams, &played);
        assert_eq!(lines[0].won, [true, false, true]);
        assert_eq!(lines[1].won, [false, true, false]);
    }
}
