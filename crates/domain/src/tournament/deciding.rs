// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Deciding games, for teams that nothing else in a table separates.

use super::standings::levels;
use super::{Played, Standing};
use crate::TeamId;

/// Where a round robin stands once all of its matches are over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// These two teams still have to play a deciding game.
    Game(TeamId, TeamId),
    /// Every place is known, from the first one down.
    Places(Vec<TeamId>),
}

/// Finds the next deciding game of a round robin whose matches are all over, or
/// its final places.
///
/// Level teams play one game at a time, and every game gives a place away. The
/// last two of `teams` play first. The loser gets the worst place that is left,
/// and the winner plays the next team. The last winner gets the best place.
#[must_use]
pub fn decide(teams: &[TeamId], played: &[Played], deciding: &[Played]) -> Decision {
    let mut places = Vec::new();
    for level in levels(teams, played) {
        let Ladder { left, placed } = Ladder::new(level, deciding);
        if let [.., first, second] = &*left {
            return Decision::Game(first.team.clone(), second.team.clone());
        }
        places.extend(left.into_iter().chain(placed).map(|line| line.team));
    }
    Decision::Places(places)
}

/// The table of a round robin. A deciding game isn't a match that a team won or
/// lost. Only its loser moves, because the winner is still level with the others.
#[must_use]
pub fn decided_standings(
    teams: &[TeamId],
    played: &[Played],
    deciding: &[Played],
) -> Vec<Standing> {
    let in_order = |level| {
        let Ladder { left, placed } = Ladder::new(level, deciding);
        left.into_iter().chain(placed)
    };
    levels(teams, played)
        .into_iter()
        .flat_map(in_order)
        .collect()
}

/// Level teams while they play for their places.
struct Ladder {
    /// Those who can still get the best place. The last two play next.
    left: Vec<Standing>,
    /// Those who have lost, from the best place down.
    placed: Vec<Standing>,
}

impl Ladder {
    fn new(level: Vec<Standing>, deciding: &[Played]) -> Self {
        let mut left = level;
        let mut placed = Vec::new();
        for game in deciding {
            let (first, second) = &game.teams;
            let (won, lost) = game.score.games();
            let (winner, loser) = if won > lost {
                (first, second)
            } else {
                (second, first)
            };
            let place_of = |team: &TeamId| left.iter().position(|line| line.team == *team);
            // Both are missing if the game was for other places.
            let (Some(from), Some(_)) = (place_of(loser), place_of(winner)) else {
                continue;
            };
            // The winner is the last one left when `teams` has the order of the draw.
            placed.insert(0, left.remove(from));
        }
        Self { left, placed }
    }
}

#[cfg(test)]
mod tests {
    use super::{Decision, decide, decided_standings};
    use crate::{BestOf, Played, Score, TeamId};

    fn teams(names: &str) -> Vec<TeamId> {
        let team = |name: char| TeamId::new(&name.to_string()).unwrap();
        names.chars().map(team).collect()
    }

    /// Each match is written as `ab`, and the first team won.
    fn played(text: &str) -> Vec<Played> {
        let game = |pair: &str| {
            let pair = teams(pair);
            Played {
                teams: (pair[0].clone(), pair[1].clone()),
                score: Score::new(BestOf::new(1).unwrap(), 1, 0).unwrap(),
            }
        };
        text.split_whitespace().map(game).collect()
    }

    fn lost(text: &str) -> Vec<Played> {
        let score = Score::new(BestOf::new(1).unwrap(), 0, 1).unwrap();
        let all = played(text).into_iter();
        all.map(|one| Played { score, ..one }).collect()
    }

    fn shown(decision: &Decision) -> String {
        let name = |team: &TeamId| team.to_string().replace("team:", "");
        match decision {
            Decision::Game(first, second) => format!("{} plays {}", name(first), name(second)),
            Decision::Places(places) => places.iter().map(name).collect(),
        }
    }

    #[test]
    fn a_table_without_ties_needs_no_game() {
        let all = played("ab ac bc");
        assert_eq!(shown(&decide(&teams("cba"), &all, &[])), "abc");
    }

    // spec: COMP-015
    #[test]
    fn three_teams_that_beat_each_other_play_it_out() {
        // All three beat d, and then each other in a circle.
        let all = played("ad bd cd ab bc ca");
        let decided = |deciding: &[Played]| shown(&decide(&teams("abcd"), &all, deciding));
        assert_eq!(decided(&[]), "b plays c");
        assert_eq!(decided(&played("bc")), "a plays b");
        assert_eq!(decided(&lost("bc")), "a plays c");
        assert_eq!(decided(&played("bc ab")), "abcd");
        assert_eq!(decided(&[played("bc"), lost("ab")].concat()), "bacd");
        assert_eq!(decided(&[lost("bc"), lost("ac")].concat()), "cabd");
    }

    #[test]
    fn two_ties_are_decided_one_after_the_other() {
        // a, b and c beat d, e and f, and both groups form a circle.
        let all = played("ad ae af bd be bf cd ce cf ab bc ca de ef fd");
        let decided = |deciding: &str| shown(&decide(&teams("abcdef"), &all, &played(deciding)));
        assert_eq!(decided("bc ab"), "e plays f");
        assert_eq!(decided("bc ab ef de"), "abcdef");
    }

    #[test]
    fn a_tie_that_the_games_decide_needs_no_other() {
        // a and b have the same record, and a won their match.
        let all = played("ab bc ca ad bd dc");
        assert_eq!(shown(&decide(&teams("dcba"), &all, &[])), "abdc");
    }

    #[test]
    fn a_deciding_game_moves_teams_but_is_no_win() {
        let all = played("ad bd cd ab bc ca");
        let lines = |deciding: &str| -> Vec<String> {
            let deciding = played(deciding);
            let lines = decided_standings(&teams("abcd"), &all, &deciding).into_iter();
            let line = |line: crate::Standing| {
                let team = line.team.to_string().replace("team:", "");
                format!("{team} {}-{}", line.wins(), line.losses())
            };
            lines.map(line).collect()
        };
        assert_eq!(lines(""), ["a 2-1", "b 2-1", "c 2-1", "d 0-3"]);
        assert_eq!(lines("cb"), ["a 2-1", "c 2-1", "b 2-1", "d 0-3"]);
        assert_eq!(lines("cb ca"), ["c 2-1", "a 2-1", "b 2-1", "d 0-3"]);
        // Whoever wins is still level with the others, and stays where they were.
        assert_eq!(lines("ac"), ["a 2-1", "b 2-1", "c 2-1", "d 0-3"]);
    }
}
