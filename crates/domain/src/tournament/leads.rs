// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{Origin, Places, Play, Side, Stage, Stages};
use crate::Key;

/// Where a place of a stage leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lead<'a> {
    /// The key of the later stage.
    pub key: &'a Key,
    /// The later stage.
    pub stage: &'a Stage,
    /// The team's place in that stage's list.
    pub seed: usize,
}

impl Stages {
    /// Where a team goes after it finishes a stage in this place, or nothing if
    /// the split is over for it.
    #[must_use]
    pub fn lead(&self, from: &Key, place: usize) -> Option<Lead<'_>> {
        self.all().iter().find_map(|(key, stage)| {
            let seed = seed(stage.sources(), from, place)?;
            Some(Lead { key, stage, seed })
        })
    }

    /// The stage and the place that a seed comes from, or nothing if it comes from
    /// outside the split.
    #[must_use]
    pub fn source(&self, stage: &Key, seed: usize) -> Option<(&Key, usize)> {
        let mut before = 0;
        for places in self.all().get(stage)?.sources() {
            let until = before + places.width();
            if (before + 1..=until).contains(&seed) {
                let stage = own_stage(places)?;
                return Some((stage, places.from.get() + seed - before - 1));
            }
            before = until;
        }
        None
    }

    /// How many teams go on from a stage to a later one.
    #[must_use]
    pub fn go_on(&self, from: &Key) -> usize {
        let all = self.all().iter().flat_map(|(_, stage)| stage.sources());
        let own = all.filter(|places| own_stage(places) == Some(from));
        own.map(Places::width).sum()
    }
}

impl Lead<'_> {
    /// Whether the team waits for the winner of an earlier match, while others
    /// already play.
    #[must_use]
    pub fn skips_a_round(&self) -> bool {
        let Play::Bracket(bracket) = &self.stage.play else {
            return false;
        };
        let is_ours = |side: &Side| matches!(side, Side::Seed(seed) if seed.get() == self.seed);
        bracket.matches.iter().any(|(_, game)| {
            let (first, second) = &game.sides;
            (is_ours(first) && !is_seed(second)) || (is_ours(second) && !is_seed(first))
        })
    }
}

const fn is_seed(side: &Side) -> bool {
    matches!(side, Side::Seed(_))
}

/// The stage of the same split that has these places.
const fn own_stage(places: &Places) -> Option<&Key> {
    match &places.of {
        Origin::Stage(stage) => Some(stage),
        Origin::Split(_) => None,
    }
}

fn seed(sources: &[Places], from: &Key, place: usize) -> Option<usize> {
    let mut before = 0;
    for places in sources {
        let has_it = (places.from.get()..=places.to.get()).contains(&place);
        if own_stage(places) == Some(from) && has_it {
            return Some(before + place + 1 - places.from.get());
        }
        before += places.width();
    }
    None
}

#[cfg(test)]
mod tests {
    use jiff::civil::{Weekday, date};

    use crate::tournament::bracket::tests::key;
    use crate::{
        BestOf, Bracket, BracketMatch, Count, Entrants, Keyed, Name, Origin, Places, Play,
        RoundRobin, Side, Stage, Stages, Weekdays,
    };

    fn count(number: i64) -> Count {
        Count::new(number).unwrap()
    }

    fn stage(from: &[(&str, i64, i64)], play: Play) -> Stage {
        let places = from.iter().map(|(stage, from, to)| Places {
            of: Origin::Stage(key(stage)),
            from: count(*from),
            to: count(*to),
        });
        Stage {
            name: Name::new("Stage").unwrap(),
            entrants: if from.is_empty() {
                Entrants::Everyone
            } else {
                Entrants::From(places.collect())
            },
            play,
        }
    }

    fn bracket(day: i8, games: &[(&str, Side, Side)], ranking: Vec<Side>) -> Play {
        let games = (day..).zip(games).map(|(day, (name, first, second))| {
            let game = BracketMatch {
                date: date(2027, 2, day),
                best_of: BestOf::new(3).unwrap(),
                sides: (first.clone(), second.clone()),
            };
            (key(name), game)
        });
        Play::Bracket(Bracket {
            matches: Keyed::new(games.collect()).unwrap(),
            ranking,
        })
    }

    /// Places 1 and 2 go to the finals, where the first one waits. Places 3 and
    /// 4 play for the last place there, and the fifth team is out.
    fn stages() -> Stages {
        let seed = |place| Side::Seed(count(place));
        let (winner, loser) = (
            |name| Side::Winner(key(name)),
            |name| Side::Loser(key(name)),
        );
        let regular = Play::RoundRobin(RoundRobin {
            starts: date(2027, 1, 16),
            days: Weekdays::new(vec![Weekday::Saturday, Weekday::Sunday]).unwrap(),
            matches_a_day: count(2),
            times: count(1),
            best_of: BestOf::new(1).unwrap(),
        });
        let last_place = bracket(
            8,
            &[("only", seed(1), seed(2))],
            vec![winner("only"), loser("only")],
        );
        let finals = bracket(
            10,
            &[
                ("first", seed(2), seed(3)),
                ("final", winner("first"), seed(1)),
            ],
            vec![winner("final"), loser("final"), loser("first")],
        );
        let stages = vec![
            (key("regular"), stage(&[], regular)),
            (key("last_place"), stage(&[("regular", 3, 4)], last_place)),
            (
                key("finals"),
                stage(&[("last_place", 1, 1), ("regular", 1, 2)], finals),
            ),
        ];
        Stages::new(5, Keyed::new(stages).unwrap()).unwrap()
    }

    // spec: COMP-005
    #[test]
    fn each_place_leads_to_the_stage_that_takes_it() {
        let stages = stages();
        let lead = |place| {
            let lead = stages.lead(&key("regular"), place)?;
            Some((lead.key.to_string(), lead.seed))
        };
        let to = |stage: &str, seed| Some((stage.to_owned(), seed));
        assert_eq!(lead(1), to("finals", 2));
        assert_eq!(lead(2), to("finals", 3));
        assert_eq!(lead(3), to("last_place", 1));
        assert_eq!(lead(4), to("last_place", 2));
        assert_eq!(lead(5), None);
        assert_eq!(stages.lead(&key("finals"), 1), None);
    }

    #[test]
    fn a_seed_says_where_it_comes_from() {
        let stages = stages();
        let source = |stage, seed| {
            let (from, place) = stages.source(&key(stage), seed)?;
            Some((from.to_string(), place))
        };
        let from = |stage: &str, place| Some((stage.to_owned(), place));
        assert_eq!(source("finals", 1), from("last_place", 1));
        assert_eq!(source("finals", 2), from("regular", 1));
        assert_eq!(source("finals", 3), from("regular", 2));
        assert_eq!(source("finals", 4), None);
        assert_eq!(source("finals", 0), None);
        assert_eq!(source("last_place", 2), from("regular", 4));
        assert_eq!(source("regular", 1), None);
    }

    #[test]
    fn a_stage_says_how_many_go_on() {
        let stages = stages();
        let go_on = ["regular", "last_place", "finals"].map(|name| stages.go_on(&key(name)));
        assert_eq!(go_on, [4, 1, 0]);
    }

    #[test]
    fn only_a_team_that_waits_for_a_winner_skips_a_round() {
        let stages = stages();
        let skips = |from, place| {
            let lead = stages.lead(&key(from), place).unwrap();
            lead.skips_a_round()
        };
        assert!(skips("last_place", 1));
        assert!(!skips("regular", 1));
        assert!(!skips("regular", 2));
        assert!(!skips("regular", 3));
    }
}
