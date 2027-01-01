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

/// Draws the first split of every tournament in the first season. Only stages
/// whose teams are known from the start have a draw.
///
/// Nobody knows the calendar of a later split until the one before it ends.
///
/// The draw of a stage depends only on the seed, its name, the season and its
/// teams. A mod that adds another tournament doesn't change it.
#[must_use]
pub fn first_draws(world: &World, seed: u64) -> Vec<Drawn> {
    let mut draws = Vec::new();
    for (id, tournament) in &world.tournaments {
        let teams = tournament.teams.as_slice();
        if let Some((split_key, split)) = tournament.splits.iter().next() {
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

    use super::first_draws;
    use crate::World;
    use crate::test_world::{cup, world};

    const TEAMS: [&str; 3] = ["team:empty", "team:strong", "team:weak"];

    fn with(ids: &[&str]) -> World {
        let tournaments = ids
            .iter()
            .map(|id| (id.parse().unwrap(), cup(TEAMS)))
            .collect();
        World {
            tournaments,
            ..world()
        }
    }

    // spec: COMP-013
    #[test]
    fn only_the_first_split_is_drawn_from_the_start() {
        let draws = first_draws(&with(&["tournament:cup"]), 7);
        let stages: Vec<(String, String, usize)> = draws
            .iter()
            .map(|draw| {
                let (split, stage) = (draw.split.to_string(), draw.stage.to_string());
                (split, stage, draw.matches.len())
            })
            .collect();
        assert_eq!(stages, [("one".to_owned(), "all".to_owned(), 3)]);
    }

    // spec: COMP-012
    #[test]
    fn the_same_save_always_has_the_same_draw() {
        let cup = first_draws(&with(&["tournament:cup"]), 7);
        assert_eq!(first_draws(&with(&["tournament:cup"]), 7), cup);
        let more = first_draws(&with(&["tournament:a_mod", "tournament:cup"]), 7);
        assert_eq!(more[1..], cup);
    }

    // spec: COMP-012
    #[test]
    fn every_save_and_every_stage_has_its_own_draw() {
        let world = with(&["tournament:cup", "tournament:other"]);
        let orders: BTreeSet<String> = (0..100)
            .map(|seed| format!("{:?}", first_draws(&world, seed)[0].matches))
            .collect();
        // Three teams have six orders.
        assert_eq!(orders.len(), 6);
        let together = (0..20).filter(|seed| {
            let draws = first_draws(&world, *seed);
            draws[0].matches == draws[1].matches
        });
        assert!(together.count() < 15);
    }
}
