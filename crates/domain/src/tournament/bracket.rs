// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use jiff::civil::Date;

use super::{BadStage, Match};
use crate::{BestOf, Count, Key, Keyed, TeamId};

/// A stage in which each match says where its teams come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bracket {
    /// Every match. One can only take teams from those before it.
    pub matches: Keyed<BracketMatch>,
    /// The final places, from the winner down.
    pub ranking: Vec<Side>,
}

/// A match of a bracket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BracketMatch {
    /// The day it is played.
    pub date: Date,
    /// How long it is.
    pub best_of: BestOf,
    /// Who plays.
    pub sides: (Side, Side),
}

/// A team of a bracket, before anyone knows which one it is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    /// The team in this place of the stage's list.
    Seed(Count),
    /// Who wins a match.
    Winner(Key),
    /// Who loses a match.
    Loser(Key),
}

/// As packages write it.
impl fmt::Display for Side {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Seed(seed) => write!(formatter, "Seed({})", seed.get()),
            Self::Winner(key) => write!(formatter, "Winner(\"{key}\")"),
            Self::Loser(key) => write!(formatter, "Loser(\"{key}\")"),
        }
    }
}

/// A bracket with its teams and the matches that are over.
#[derive(Debug, Clone, Copy)]
pub struct BracketState<'a> {
    bracket: &'a Bracket,
    seeds: &'a [TeamId],
    /// The winner and the loser of each match that is over.
    results: &'a BTreeMap<Key, (TeamId, TeamId)>,
}

impl<'a> BracketState<'a> {
    /// Looks at a bracket in which these teams play, in seed order.
    #[must_use]
    pub const fn new(
        bracket: &'a Bracket,
        seeds: &'a [TeamId],
        results: &'a BTreeMap<Key, (TeamId, TeamId)>,
    ) -> Self {
        Self {
            bracket,
            seeds,
            results,
        }
    }

    /// Who a side is, if anyone knows yet.
    #[must_use]
    pub fn team(&self, side: &Side) -> Option<&'a TeamId> {
        match side {
            Side::Seed(seed) => self.seeds.get(seed.get() - 1),
            Side::Winner(of) => self.results.get(of).map(|(winner, _)| winner),
            Side::Loser(of) => self.results.get(of).map(|(_, loser)| loser),
        }
    }

    /// Each match in order, or nothing in its place if a team of it isn't known.
    pub fn matches(&self) -> impl Iterator<Item = Option<Match>> {
        self.bracket.matches.iter().map(|(_, one)| {
            let (first, second) = &one.sides;
            Some(Match {
                date: one.date,
                best_of: one.best_of,
                teams: (self.team(first)?.clone(), self.team(second)?.clone()),
            })
        })
    }

    /// The final places from the winner down, once all of them are known.
    #[must_use]
    pub fn places(&self) -> Option<Vec<TeamId>> {
        let places = self.bracket.ranking.iter();
        places.map(|side| self.team(side).cloned()).collect()
    }
}

impl Bracket {
    /// The day of each match, if the bracket works for this many teams.
    pub(super) fn days(&self, teams: usize) -> Result<Vec<Date>, BadStage> {
        self.follow(teams).map_err(|reason| {
            let room = self.seeds();
            let is_seed = matches!(
                reason,
                BadStage::NoSuchSide(Side::Seed(_)) | BadStage::SideUnused(Side::Seed(_))
            );
            // Then no seed is wrong by itself.
            if is_seed && room != teams {
                return BadStage::Room { room, found: teams };
            }
            reason
        })
    }

    /// How many teams there is room for.
    fn seeds(&self) -> usize {
        let games = self.matches.iter();
        let sides = games.flat_map(|(_, game)| [&game.sides.0, &game.sides.1]);
        let all = sides.chain(&self.ranking);
        let seeds: BTreeSet<&Side> = all.filter(|side| matches!(side, Side::Seed(_))).collect();
        seeds.len()
    }

    /// The day of each match. Every seed, winner and loser must lead to exactly one
    /// match or final place, so no team gets lost.
    fn follow(&self, teams: usize) -> Result<Vec<Date>, BadStage> {
        // Each side that is still free, and the day it is known if a match decides it.
        let seeds = (1..).map_while(Count::new).take(teams);
        let mut free: BTreeMap<Side, Option<Date>> =
            seeds.map(|seed| (Side::Seed(seed), None)).collect();
        let mut used = Vec::new();
        let mut dates = Vec::new();
        for (key, game) in self.matches.iter() {
            let (first, second) = &game.sides;
            let first = take(first, &mut free, &mut used)?;
            let known = first.max(take(second, &mut free, &mut used)?);
            if known.is_some_and(|known| known >= game.date) {
                return Err(BadStage::MatchTooEarly(key.clone()));
            }
            free.insert(Side::Winner(key.clone()), Some(game.date));
            free.insert(Side::Loser(key.clone()), Some(game.date));
            dates.push(game.date);
        }
        for side in &self.ranking {
            take(side, &mut free, &mut used)?;
        }
        if let Some((side, _)) = free.pop_first() {
            return Err(BadStage::SideUnused(side));
        }
        Ok(dates)
    }
}

fn take(
    side: &Side,
    free: &mut BTreeMap<Side, Option<Date>>,
    used: &mut Vec<Side>,
) -> Result<Option<Date>, BadStage> {
    if used.contains(side) {
        return Err(BadStage::SideTwice(side.clone()));
    }
    let known = free
        .remove(side)
        .ok_or_else(|| BadStage::NoSuchSide(side.clone()))?;
    used.push(side.clone());
    Ok(known)
}

#[cfg(test)]
pub(super) mod tests {
    use std::collections::BTreeMap;

    use jiff::civil::date;

    use super::{Bracket, BracketMatch, BracketState, Side};
    use crate::{BadStage, BestOf, Count, Key, Keyed, Match, TeamId};

    pub(in crate::tournament) fn key(text: &str) -> Key {
        Key::new(text).unwrap()
    }

    pub(in crate::tournament) fn seed(place: i64) -> Side {
        Side::Seed(Count::new(place).unwrap())
    }

    pub(in crate::tournament) fn winner(game: &str) -> Side {
        Side::Winner(key(game))
    }

    pub(in crate::tournament) fn loser(game: &str) -> Side {
        Side::Loser(key(game))
    }

    pub(in crate::tournament) type Game = (&'static str, i8, Side, Side);

    pub(in crate::tournament) fn games() -> Vec<Game> {
        vec![
            ("first", 7, seed(1), seed(2)),
            ("second", 7, seed(3), seed(4)),
            ("last", 10, loser("first"), winner("second")),
        ]
    }

    pub(in crate::tournament) fn ranking() -> Vec<Side> {
        vec![
            winner("first"),
            winner("last"),
            loser("last"),
            loser("second"),
        ]
    }

    /// Every match is in February.
    pub(in crate::tournament) fn play_in(games: Vec<Game>, ranking: Vec<Side>) -> Bracket {
        let games = games.into_iter().map(|(name, day, first, second)| {
            let game = BracketMatch {
                date: date(2027, 2, day),
                best_of: BestOf::new(3).unwrap(),
                sides: (first, second),
            };
            (key(name), game)
        });
        Bracket {
            matches: Keyed::new(games.collect()).unwrap(),
            ranking,
        }
    }

    fn with_bracket(games: Vec<Game>, ranking: Vec<Side>) -> BadStage {
        play_in(games, ranking).days(4).unwrap_err()
    }

    #[test]
    fn every_team_of_a_bracket_has_one_way_to_go() {
        let no_such = |side| BadStage::NoSuchSide(side);
        let mut wrong = games();
        wrong[1].3 = seed(5);
        assert_eq!(with_bracket(wrong, ranking()), no_such(seed(5)));
        let mut wrong = games();
        wrong[1].3 = winner("last");
        assert_eq!(with_bracket(wrong, ranking()), no_such(winner("last")));
        let mut wrong = games();
        wrong[1].2 = seed(2);
        assert_eq!(with_bracket(wrong, ranking()), BadStage::SideTwice(seed(2)));

        let lost = with_bracket(games(), ranking()[..3].to_vec());
        assert_eq!(lost, BadStage::SideUnused(loser("second")));
        let mut wrong = ranking();
        wrong[1] = winner("second");
        let twice = with_bracket(games(), wrong);
        assert_eq!(twice, BadStage::SideTwice(winner("second")));
    }

    // spec: COMP-002
    #[test]
    fn a_bracket_has_room_for_its_teams() {
        for found in [3, 5] {
            let days = play_in(games(), ranking()).days(found);
            assert_eq!(days, Err(BadStage::Room { room: 4, found }));
        }
    }

    #[test]
    fn a_match_waits_for_its_teams() {
        let last_on = |day| {
            let mut games = games();
            games[2].1 = day;
            play_in(games, ranking()).days(4)
        };
        assert_eq!(last_on(7), Err(BadStage::MatchTooEarly(key("last"))));
        let days = [7, 7, 8].map(|day| date(2027, 2, day));
        assert_eq!(last_on(8), Ok(days.to_vec()));
    }

    #[test]
    fn a_side_reads_as_packages_write_it() {
        let shown = [seed(3), winner("a"), loser("a")].map(|side| side.to_string());
        assert_eq!(shown, ["Seed(3)", "Winner(\"a\")", "Loser(\"a\")"]);
    }

    #[test]
    fn results_say_who_plays_next() {
        let bracket = play_in(games(), ranking());
        let teams: Vec<TeamId> = ["a", "b", "c", "d"]
            .map(|id| TeamId::new(id).unwrap())
            .into();
        let mut results = BTreeMap::new();
        let pairs = |results: &BTreeMap<Key, (TeamId, TeamId)>| -> Vec<Option<String>> {
            let state = BracketState::new(&bracket, &teams, results);
            let name = |team: &TeamId| team.to_string().replace("team:", "");
            let pair = |one: Match| format!("{}{}", name(&one.teams.0), name(&one.teams.1));
            state.matches().map(|one| one.map(pair)).collect()
        };
        let known = |text: &str| Some(text.to_owned());
        assert_eq!(pairs(&results), [known("ab"), known("cd"), None]);
        let team = |index: usize| teams[index].clone();
        results.insert(key("first"), (team(1), team(0)));
        assert_eq!(pairs(&results), [known("ab"), known("cd"), None]);
        results.insert(key("second"), (team(2), team(3)));
        assert_eq!(pairs(&results), [known("ab"), known("cd"), known("ac")]);
        let places = |results: &BTreeMap<Key, (TeamId, TeamId)>| {
            BracketState::new(&bracket, &teams, results).places()
        };
        assert_eq!(places(&results), None);
        results.insert(key("last"), (team(2), team(0)));
        let expected = [team(1), team(2), team(0), team(3)];
        assert_eq!(places(&results).as_deref(), Some(&expected[..]));
    }
}
