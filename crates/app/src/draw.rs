// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{Entrants, Key, Match, Play, RoundRobin, Stage, TournamentId};

use crate::World;
use crate::random::stream;

/// The first season of a career. The next one is 2.
pub const FIRST_SEASON: u16 = 1;

/// The matches of a stage in one season, in the order they are played.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drawn {
    /// The tournament.
    pub tournament: TournamentId,
    /// The split.
    pub split: Key,
    /// The stage.
    pub stage: Key,
    /// Its matches.
    pub matches: Vec<Match>,
}

/// Draws every stage of the first season whose teams are known from the start.
///
/// The draw of a stage depends only on the seed, its name, the season and its
/// teams. A mod that adds another tournament doesn't change it.
#[must_use]
pub fn first_draws(world: &World, seed: u64) -> Vec<Drawn> {
    let mut draws = Vec::new();
    for (id, tournament) in &world.tournaments {
        let teams = tournament.teams.as_slice();
        for (split_key, split) in tournament.splits.iter() {
            let first = split.stages.all().iter().filter_map(|(stage_key, stage)| {
                let round_robin = open_to_all(stage)?;
                let label = format!("draw:{id}/{split_key}/{stage_key}/{FIRST_SEASON}");
                Some(Drawn {
                    tournament: id.clone(),
                    split: split_key.clone(),
                    stage: stage_key.clone(),
                    matches: round_robin.draw(teams, &mut stream(seed, &label)),
                })
            });
            draws.extend(first);
        }
    }
    draws
}

fn open_to_all(stage: &Stage) -> Option<&RoundRobin> {
    match (&stage.entrants, &stage.play) {
        (Entrants::Everyone, Play::RoundRobin(round_robin)) => Some(round_robin),
        (Entrants::From(_), _) | (_, Play::Bracket(_)) => None,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use domain::{
        BestOf, Bracket, BracketMatch, Count, Entrants, Key, Keyed, Name, Places, Play, RoundRobin,
        Side, Split, Stage, Stages, TeamId, TeamList, Tournament, Weekday, Weekdays,
    };

    use super::first_draws;
    use crate::World;
    use crate::test_world::world;

    fn key(text: &str) -> Key {
        Key::new(text).unwrap()
    }

    fn stage(entrants: Entrants, play: Play) -> Stage {
        Stage {
            name: Name::new("Stage").unwrap(),
            entrants,
            play,
        }
    }

    fn round_robin(starts: &str) -> Play {
        Play::RoundRobin(RoundRobin {
            starts: starts.parse().unwrap(),
            days: Weekdays::new(vec![Weekday::Saturday]).unwrap(),
            matches_a_day: Count::new(1).unwrap(),
            times: Count::new(1).unwrap(),
            best_of: BestOf::new(3).unwrap(),
        })
    }

    fn final_match() -> Play {
        let seed = |number| Side::Seed(Count::new(number).unwrap());
        let last = key("last");
        let one = BracketMatch {
            date: "2027-03-20".parse().unwrap(),
            best_of: BestOf::new(5).unwrap(),
            sides: (seed(1), seed(2)),
        };
        Play::Bracket(Bracket {
            matches: Keyed::new(vec![(last.clone(), one)]).unwrap(),
            ranking: vec![Side::Winner(last.clone()), Side::Loser(last)],
        })
    }

    /// Two splits, each with a stage for everyone, one for the best and a final.
    fn cup() -> Tournament {
        let teams = ["team:empty", "team:strong", "team:weak"];
        let teams: Vec<TeamId> = teams.map(|id| id.parse().unwrap()).into();
        let best = |stage| {
            Entrants::From(vec![Places {
                stage: key(stage),
                from: Count::new(1).unwrap(),
                to: Count::new(2).unwrap(),
            }])
        };
        let split = |name| {
            let stages = Keyed::new(vec![
                (
                    key("all"),
                    stage(Entrants::Everyone, round_robin("2027-01-16")),
                ),
                (key("best"), stage(best("all"), round_robin("2027-03-06"))),
                (key("final"), stage(best("best"), final_match())),
            ]);
            let split = Split {
                name: Name::new("Split").unwrap(),
                stages: Stages::new(3, stages.unwrap()).unwrap(),
            };
            (key(name), split)
        };
        Tournament {
            name: Name::new("Cup").unwrap(),
            full_name: None,
            region: None,
            teams: TeamList::new(teams).unwrap(),
            splits: Keyed::new(vec![split("one"), split("two")]).unwrap(),
        }
    }

    fn with(ids: &[&str]) -> World {
        let tournaments = ids.iter().map(|id| (id.parse().unwrap(), cup())).collect();
        World {
            tournaments,
            ..world()
        }
    }

    #[test]
    fn only_a_round_robin_of_every_team_is_drawn_from_the_start() {
        let draws = first_draws(&with(&["tournament:cup"]), 7);
        let stages: Vec<(String, String, usize)> = draws
            .iter()
            .map(|draw| {
                let (split, stage) = (draw.split.to_string(), draw.stage.to_string());
                (split, stage, draw.matches.len())
            })
            .collect();
        let all = |split: &str| (split.to_owned(), "all".to_owned(), 3);
        assert_eq!(stages, [all("one"), all("two")]);
    }

    // spec: COMP-012
    #[test]
    fn the_same_save_always_has_the_same_draw() {
        let cup = first_draws(&with(&["tournament:cup"]), 7);
        assert_eq!(first_draws(&with(&["tournament:cup"]), 7), cup);
        let more = first_draws(&with(&["tournament:a_mod", "tournament:cup"]), 7);
        assert_eq!(more[2..], cup);
    }

    // spec: COMP-012
    #[test]
    fn every_save_and_every_stage_has_its_own_draw() {
        let draws = |seeds: std::ops::Range<u64>, split: usize| -> BTreeSet<String> {
            seeds
                .map(|seed| {
                    let draws = first_draws(&with(&["tournament:cup"]), seed);
                    format!("{:?}", draws[split].matches)
                })
                .collect()
        };
        // Three teams have six orders.
        assert_eq!(draws(0..100, 0).len(), 6);
        let together = (0..20).filter(|seed| {
            let draws = first_draws(&with(&["tournament:cup"]), *seed);
            draws[0].matches == draws[1].matches
        });
        assert!(together.count() < 15);
    }
}
