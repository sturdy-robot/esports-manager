// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What people call each match of a bracket, and where it belongs.

use std::collections::{BTreeMap, BTreeSet};
use std::iter;

use super::{Bracket, BracketMatch, Side};
use crate::Key;

/// What people call a match of a bracket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Round {
    /// The last match, for first place.
    Final,
    /// The last match of a bracket in which teams can lose once.
    GrandFinal,
    /// Its winner waits in the grand final.
    UpperFinal,
    /// Its winner gets the other place in the grand final.
    LowerFinal,
    /// Its winner plays in the final, or in the upper final.
    Semifinal,
    /// Its winner plays in a semifinal.
    Quarterfinal,
    /// The losers of the semifinals play for the third place.
    ThirdPlace,
    /// A round before those with names, from 1.
    Number(usize),
    /// A round of the lower bracket before its final, from 1.
    Lower(usize),
    /// Two teams that come from a table, by their seeds.
    Seeds(usize, usize),
    /// The last place that a play-in gives away.
    LastPlace,
}

/// Where in a bracket a match belongs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BracketPart {
    /// The matches stand beside each other, as in a play-in.
    Single,
    /// Nobody in it has lost.
    Upper,
    /// Everyone in it has lost once.
    Lower,
    /// Where both parts meet. Without a lower bracket, it is part of the upper.
    Final,
}

/// A match of a bracket, and its place in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed<'a> {
    /// Its key.
    pub key: &'a Key,
    /// The match.
    pub game: &'a BracketMatch,
    /// What people call it.
    pub round: Round,
    /// Where it belongs.
    pub part: BracketPart,
    /// How many matches a team plays at most until it, this one included.
    pub column: usize,
}

/// What a team has ahead of it in a bracket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Way<'a> {
    /// Its first match.
    pub first: &'a Key,
    /// How many matches it has to win in a row to reach the end.
    pub wins: usize,
    /// Whether it plays on after it loses the first one.
    pub has_second_chance: bool,
}

impl Bracket {
    /// Every match with its place, in the order of the list.
    #[must_use]
    pub fn placed(&self) -> Vec<Placed<'_>> {
        let shape = Shape::new(self);
        let matches = self.matches.iter();
        matches.map(|(key, game)| shape.place(key, game)).collect()
    }

    /// What a team with this seed has ahead of it.
    #[must_use]
    pub fn way(&self, seed: usize) -> Option<Way<'_>> {
        let is_seed = |side: &Side| matches!(side, Side::Seed(of) if of.get() == seed);
        let mut matches = self.matches.iter();
        let (first, _) =
            matches.find(|(_, game)| is_seed(&game.sides.0) || is_seed(&game.sides.1))?;
        let is_lost = |side: &Side| matches!(side, Side::Loser(of) if of == first);
        let mut later = self.matches.iter();
        Some(Way {
            first,
            wins: iter::successors(Some(first), |key| self.after(key)).count(),
            has_second_chance: later
                .any(|(_, game)| is_lost(&game.sides.0) || is_lost(&game.sides.1)),
        })
    }

    /// The match for first place. A play-in has none, because
    /// several of its teams go on.
    fn last(&self) -> Option<&Key> {
        match &self.ranking[..] {
            [Side::Winner(one), Side::Loser(other), ..] if one == other => Some(one),
            _ => None,
        }
    }

    /// The match that the winner of this one plays next.
    fn after(&self, key: &Key) -> Option<&Key> {
        let is_winner = |side: &Side| matches!(side, Side::Winner(of) if of == key);
        let mut matches = self.matches.iter();
        let next = matches.find(|(_, game)| is_winner(&game.sides.0) || is_winner(&game.sides.1));
        next.map(|(key, _)| key)
    }
}

/// What the names of the matches depend on.
struct Shape<'a> {
    bracket: &'a Bracket,
    last: Option<&'a Key>,
    /// The column of each match.
    columns: BTreeMap<&'a Key, usize>,
    /// The matches between teams that have all lost once.
    lower: BTreeSet<&'a Key>,
}

impl<'a> Shape<'a> {
    fn new(bracket: &'a Bracket) -> Self {
        let mut columns: BTreeMap<&Key, usize> = BTreeMap::new();
        let mut lower: BTreeSet<&Key> = BTreeSet::new();
        // A match only comes after those that it takes its teams from.
        for (key, game) in by_date(bracket) {
            let before = |side: &Side| match side {
                Side::Seed(_) => 0,
                Side::Winner(of) | Side::Loser(of) => columns.get(of).copied().unwrap_or(0),
            };
            let has_lost = |side: &Side| match side {
                Side::Seed(_) => false,
                Side::Winner(of) => lower.contains(of),
                Side::Loser(_) => true,
            };
            let (first, second) = &game.sides;
            let column = before(first).max(before(second)) + 1;
            if has_lost(first) && has_lost(second) {
                lower.insert(key);
            }
            columns.insert(key, column);
        }
        let last = bracket.last();
        // A match for the third place isn't a lower bracket. Nobody comes back from it.
        let comes_back = lower.iter().any(|key| bracket.after(key) == last);
        if last.is_none() || !comes_back {
            lower.clear();
        }
        Self {
            bracket,
            last,
            columns,
            lower,
        }
    }

    fn place(&self, key: &'a Key, game: &'a BracketMatch) -> Placed<'a> {
        let column = self.columns.get(key).copied().unwrap_or(1);
        let has_lower = !self.lower.is_empty();
        let part = if self.last.is_none() {
            BracketPart::Single
        } else if self.lower.contains(key) {
            BracketPart::Lower
        } else if has_lower && self.last == Some(key) {
            BracketPart::Final
        } else {
            BracketPart::Upper
        };
        let round = match part {
            BracketPart::Single => single(game, column),
            BracketPart::Lower => self.lower_round(key, column),
            BracketPart::Upper | BracketPart::Final => self.upper_round(key, game, column),
        };
        Placed {
            key,
            game,
            round,
            part,
            column,
        }
    }

    fn upper_round(&self, key: &Key, game: &BracketMatch, column: usize) -> Round {
        let has_lower = !self.lower.is_empty();
        if self.last == Some(key) {
            return if has_lower {
                Round::GrandFinal
            } else {
                Round::Final
            };
        }
        let after = |key: Option<&'a Key>| key.and_then(|key| self.bracket.after(key));
        let next = self.bracket.after(key);
        let second = after(next);
        let is_last = |key: Option<&Key>| key.is_some() && key == self.last;
        if matches!(&game.sides, (Side::Loser(_), Side::Loser(_))) {
            Round::ThirdPlace
        } else if has_lower {
            match () {
                () if is_last(next) => Round::UpperFinal,
                () if is_last(second) => Round::Semifinal,
                () => Round::Number(column),
            }
        } else {
            match () {
                () if is_last(next) => Round::Semifinal,
                () if is_last(second) => Round::Quarterfinal,
                () => Round::Number(column),
            }
        }
    }

    fn lower_round(&self, key: &Key, column: usize) -> Round {
        if self.bracket.after(key) == self.last {
            return Round::LowerFinal;
        }
        let columns = self.lower.iter().filter_map(|key| self.columns.get(key));
        let before: BTreeSet<&usize> = columns.filter(|other| **other < column).collect();
        Round::Lower(before.len() + 1)
    }
}

/// The matches in the order in which they are played.
fn by_date(bracket: &Bracket) -> Vec<(&Key, &BracketMatch)> {
    let mut matches: Vec<(&Key, &BracketMatch)> = bracket.matches.iter().collect();
    matches.sort_by_key(|(_, game)| game.date);
    matches
}

fn single(game: &BracketMatch, column: usize) -> Round {
    match &game.sides {
        (Side::Seed(first), Side::Seed(second)) => Round::Seeds(first.get(), second.get()),
        _ if column == 1 => Round::Number(1),
        _ => Round::LastPlace,
    }
}

#[cfg(test)]
mod tests {
    use super::{BracketPart, Placed, Round, Way};
    use crate::tournament::bracket::tests::{
        Game, games, key, loser, play_in, ranking, seed, winner,
    };

    /// The playoffs of six teams in which everyone can lose once.
    fn playoffs() -> Vec<Game> {
        vec![
            ("u1", 13, seed(4), seed(5)),
            ("u2", 13, seed(3), seed(6)),
            ("u3", 14, seed(1), winner("u1")),
            ("u4", 14, seed(2), winner("u2")),
            ("l1", 14, loser("u1"), loser("u2")),
            ("uf", 20, winner("u3"), winner("u4")),
            ("l2", 20, loser("u3"), winner("l1")),
            ("l3", 21, loser("u4"), winner("l2")),
            ("lf", 27, loser("uf"), winner("l3")),
            ("final", 28, winner("uf"), winner("lf")),
        ]
    }

    fn places(
        games: Vec<Game>,
        ranking: Vec<super::Side>,
    ) -> Vec<(String, Round, BracketPart, usize)> {
        let bracket = play_in(games, ranking);
        let place = |one: Placed<'_>| (one.key.to_string(), one.round, one.part, one.column);
        bracket.placed().into_iter().map(place).collect()
    }

    fn expected(
        all: &[(&str, Round, BracketPart, usize)],
    ) -> Vec<(String, Round, BracketPart, usize)> {
        let owned = |(key, round, part, column): &(&str, _, _, _)| {
            ((*key).to_owned(), *round, *part, *column)
        };
        all.iter().map(owned).collect()
    }

    // spec: COMP-017
    #[test]
    fn a_bracket_with_a_second_chance_has_two_parts() {
        let all = expected(&[
            ("u1", Round::Number(1), BracketPart::Upper, 1),
            ("u2", Round::Number(1), BracketPart::Upper, 1),
            ("u3", Round::Semifinal, BracketPart::Upper, 2),
            ("u4", Round::Semifinal, BracketPart::Upper, 2),
            ("l1", Round::Lower(1), BracketPart::Lower, 2),
            ("uf", Round::UpperFinal, BracketPart::Upper, 3),
            ("l2", Round::Lower(2), BracketPart::Lower, 3),
            ("l3", Round::Lower(3), BracketPart::Lower, 4),
            ("lf", Round::LowerFinal, BracketPart::Lower, 5),
            ("final", Round::GrandFinal, BracketPart::Final, 6),
        ]);
        let ranking = || vec![winner("final"), loser("final"), loser("lf")];
        assert_eq!(places(playoffs(), ranking()), all);
        // The order of the list doesn't matter.
        let mut turned = playoffs();
        turned.reverse();
        let mut found = places(turned, ranking());
        found.reverse();
        assert_eq!(found, all);
    }

    #[test]
    fn a_plain_knockout_has_one_part() {
        let games = vec![
            ("r1", 1, seed(8), seed(9)),
            ("q1", 2, seed(1), winner("r1")),
            ("q2", 2, seed(4), seed(5)),
            ("q3", 2, seed(2), seed(7)),
            ("q4", 2, seed(3), seed(6)),
            ("s1", 3, winner("q1"), winner("q2")),
            ("s2", 3, winner("q3"), winner("q4")),
            ("third", 4, loser("s1"), loser("s2")),
            ("final", 5, winner("s1"), winner("s2")),
        ];
        let ranking = vec![winner("final"), loser("final"), winner("third")];
        let all = expected(&[
            ("r1", Round::Number(1), BracketPart::Upper, 1),
            ("q1", Round::Quarterfinal, BracketPart::Upper, 2),
            ("q2", Round::Quarterfinal, BracketPart::Upper, 1),
            ("q3", Round::Quarterfinal, BracketPart::Upper, 1),
            ("q4", Round::Quarterfinal, BracketPart::Upper, 1),
            ("s1", Round::Semifinal, BracketPart::Upper, 3),
            ("s2", Round::Semifinal, BracketPart::Upper, 2),
            ("third", Round::ThirdPlace, BracketPart::Upper, 4),
            ("final", Round::Final, BracketPart::Upper, 4),
        ]);
        assert_eq!(places(games, ranking), all);
    }

    #[test]
    fn the_matches_of_a_play_in_stand_beside_each_other() {
        let all = expected(&[
            ("first", Round::Seeds(1, 2), BracketPart::Single, 1),
            ("second", Round::Seeds(3, 4), BracketPart::Single, 1),
            ("last", Round::LastPlace, BracketPart::Single, 2),
        ]);
        assert_eq!(places(games(), ranking()), all);
    }

    #[test]
    fn two_matches_side_by_side_have_no_final() {
        let games = vec![("one", 1, seed(1), seed(4)), ("other", 1, seed(2), seed(3))];
        // The first place says who won one of them, and not both.
        let ranking = vec![winner("one"), loser("other"), winner("other"), loser("one")];
        let parts = places(games, ranking).into_iter().map(|one| one.2);
        assert_eq!(parts.collect::<Vec<_>>(), [BracketPart::Single; 2]);
    }

    #[test]
    fn a_seed_says_how_far_it_has_to_go() {
        let bracket = play_in(games(), ranking());
        let (first, second) = (key("first"), key("second"));
        let way = |first, wins, has_second_chance| {
            Some(Way {
                first,
                wins,
                has_second_chance,
            })
        };
        assert_eq!(bracket.way(2), way(&first, 1, true));
        assert_eq!(bracket.way(3), way(&second, 2, false));
        assert_eq!(bracket.way(5), None);
    }
}
