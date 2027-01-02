// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::iter;

use jiff::ToSpan;
use jiff::civil::{Date, Weekday};
use rand::Rng;
use rand::seq::SliceRandom;

use super::Match;
use crate::{BestOf, Count, TeamId};

/// A stage in which every team plays every other team.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundRobin {
    /// The first match day.
    pub starts: Date,
    /// The days of the week with matches.
    pub days: Weekdays,
    /// The most matches in a day.
    pub matches_a_day: Count,
    /// How often two teams meet.
    pub times: Count,
    /// How long each match is.
    pub best_of: BestOf,
}

/// At least one day of the week, from Monday on. None is there twice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Weekdays(Vec<Weekday>);

impl Weekdays {
    /// Makes the list, or nothing if it is empty or repeats a day.
    #[must_use]
    pub fn new(mut days: Vec<Weekday>) -> Option<Self> {
        days.sort_by_key(|day| day.to_monday_zero_offset());
        let is_first = |(index, day)| !days.iter().take(index).any(|other| other == day);
        let is_good = !days.is_empty() && days.iter().enumerate().all(is_first);
        is_good.then_some(Self(days))
    }

    /// Every day, in order.
    #[must_use]
    pub fn as_slice(&self) -> &[Weekday] {
        &self.0
    }

    /// Whether it has the day of the week of this date.
    #[must_use]
    pub fn has(&self, date: Date) -> bool {
        self.0.contains(&date.weekday())
    }
}

/// The matches of one day.
#[derive(Debug, PartialEq, Eq)]
pub struct MatchDay {
    /// The day.
    pub date: Date,
    /// Who plays, by their position in the draw. The first team comes first.
    pub pairs: Vec<(usize, usize)>,
}

impl RoundRobin {
    /// Draws the order of the teams, and returns their matches in the order they
    /// are played.
    #[must_use]
    pub fn draw(&self, teams: &[TeamId], random: &mut impl Rng) -> Vec<Match> {
        let mut drawn: Vec<&TeamId> = teams.iter().collect();
        drawn.shuffle(random);
        let team = |place: usize| drawn.get(place).map(|team| (*team).clone());
        self.match_days(teams.len())
            .into_iter()
            .flat_map(|MatchDay { date, pairs }| pairs.into_iter().map(move |pair| (date, pair)))
            .filter_map(|(date, (first, second))| {
                Some(Match {
                    date,
                    best_of: self.best_of,
                    teams: (team(first)?, team(second)?),
                })
            })
            .collect()
    }

    /// How many matches this many teams play. The deciding games for ties come
    /// after them.
    #[must_use]
    pub fn match_count(&self, teams: usize) -> usize {
        teams * teams.saturating_sub(1) / 2 * self.times.get()
    }

    /// Every match day for this many teams. Who the teams are doesn't change
    /// the days (COMP-011).
    #[must_use]
    pub fn match_days(&self, teams: usize) -> Vec<MatchDay> {
        let mut waiting: Vec<(usize, usize)> = (0..self.times.get())
            .flat_map(|time| {
                let turn = move |(a, b)| if time % 2 == 0 { (a, b) } else { (b, a) };
                every_pair(teams).into_iter().map(turn)
            })
            .collect();
        let most_days = waiting.len();
        let dates = self
            .starts
            .series(1.day())
            .filter(|date| self.days.has(*date));
        let pairs = iter::from_fn(|| {
            let today = take_day(&mut waiting, self.matches_a_day.get());
            (!today.is_empty()).then_some(today)
        });
        dates
            .take(most_days)
            .zip(pairs)
            .map(|(date, pairs)| MatchDay { date, pairs })
            .collect()
    }
}

/// Takes the next matches whose teams don't play yet on the same day.
fn take_day(waiting: &mut Vec<(usize, usize)>, most: usize) -> Vec<(usize, usize)> {
    let mut today: Vec<(usize, usize)> = Vec::new();
    waiting.retain(|&(a, b)| {
        let is_busy = today
            .iter()
            .any(|(c, d)| [a, b].contains(c) || [a, b].contains(d));
        let is_today = today.len() < most && !is_busy;
        if is_today {
            today.push((a, b));
        }
        !is_today
    });
    today
}

/// Every pair of teams, round by round. One team stays in its place and the
/// others move around it, so each plays once in a round.
fn every_pair(teams: usize) -> Vec<(usize, usize)> {
    // With an odd number, the last place is empty and its opponent rests.
    let last = (teams + teams % 2).saturating_sub(1);
    let round = |round: usize| {
        let fixed = if round.is_multiple_of(2) {
            (round, last)
        } else {
            (last, round)
        };
        let others =
            (1..=last / 2).map(move |step| ((round + step) % last, (round + last - step) % last));
        let mut pairs: Vec<(usize, usize)> = iter::once(fixed).chain(others).collect();
        // Otherwise the same team would open every match day.
        let shift = round % pairs.len();
        pairs.rotate_left(shift);
        pairs
    };
    (0..last)
        .flat_map(round)
        .filter(|(a, b)| *a.max(b) < teams)
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use jiff::civil::{Weekday, date};
    use rand_chacha::ChaCha8Rng;
    use rand_chacha::rand_core::SeedableRng;

    use super::{Match, MatchDay, RoundRobin, Weekdays};
    use crate::{BestOf, Count, TeamId};

    fn round_robin(matches_a_day: i64, times: i64) -> RoundRobin {
        RoundRobin {
            starts: date(2027, 1, 16),
            days: Weekdays::new(vec![Weekday::Saturday, Weekday::Sunday]).unwrap(),
            matches_a_day: Count::new(matches_a_day).unwrap(),
            times: Count::new(times).unwrap(),
            best_of: BestOf::new(1).unwrap(),
        }
    }

    #[test]
    fn a_week_has_each_day_once() {
        assert_eq!(Weekdays::new(vec![]), None);
        let twice = vec![Weekday::Monday, Weekday::Friday, Weekday::Monday];
        assert_eq!(Weekdays::new(twice), None);
        let order = Weekdays::new(vec![Weekday::Sunday, Weekday::Monday]).unwrap();
        assert_eq!(order.as_slice(), [Weekday::Monday, Weekday::Sunday]);
        let friday = Weekdays::new(vec![Weekday::Friday]).unwrap();
        assert!(friday.has(date(2027, 1, 1)));
        assert!(!friday.has(date(2027, 1, 2)));
    }

    #[test]
    fn eight_teams_need_seven_days_of_four_matches() {
        let days = round_robin(4, 1).match_days(8);
        let dates: Vec<_> = days.iter().map(|day| day.date).collect();
        let january = [16, 17, 23, 24, 30, 31].map(|day| date(2027, 1, day));
        assert_eq!(dates, [&january[..], &[date(2027, 2, 6)]].concat());
        assert!(days.iter().all(|day| day.pairs.len() == 4));
    }

    #[test]
    fn the_number_of_matches_is_known_before_the_draw() {
        for (teams, times, expected) in [(0, 1, 0), (1, 2, 0), (2, 1, 1), (8, 1, 28), (5, 3, 30)] {
            let round_robin = round_robin(4, times);
            assert_eq!(round_robin.match_count(teams), expected);
            let days = round_robin.match_days(teams);
            let drawn: usize = days.iter().map(|day| day.pairs.len()).sum();
            assert_eq!(drawn, expected, "{teams} teams");
        }
    }

    // spec: COMP-011
    #[test]
    fn nobody_plays_twice_in_a_day_and_everyone_meets() {
        for teams in 2..=16 {
            for (matches_a_day, times) in (1..=8).flat_map(|most| [(most, 1), (most, 2), (most, 3)])
            {
                let days = round_robin(matches_a_day, times).match_days(teams);
                check(teams, usize::try_from(times).unwrap(), &days);
            }
        }
    }

    fn check(teams: usize, times: usize, days: &[MatchDay]) {
        let mut met = BTreeMap::new();
        let mut came_first = vec![0_usize; teams];
        for MatchDay { date, pairs } in days {
            let busy: BTreeSet<usize> = pairs.iter().flat_map(|(a, b)| [*a, *b]).collect();
            assert_eq!(busy.len(), pairs.len() * 2, "{teams} teams on {date}");
            for (a, b) in pairs {
                *met.entry((*a.min(b), *a.max(b))).or_insert(0) += 1;
                came_first[*a] += 1;
            }
        }
        let pairs = (0..teams).flat_map(|a| (a + 1..teams).map(move |b| ((a, b), times)));
        assert_eq!(met, pairs.collect(), "{teams} teams");
        let matches = (teams - 1) * times;
        for first in came_first {
            assert!(
                first.abs_diff(matches - first) <= 1,
                "{teams} teams: {first}"
            );
        }
    }

    #[test]
    fn a_day_is_full_until_the_last_ones() {
        for (teams, matches_a_day) in [(8, 2), (8, 4), (10, 2), (10, 5), (14, 2), (14, 4)] {
            let days = round_robin(matches_a_day, 1).match_days(teams);
            let most = usize::try_from(matches_a_day).unwrap();
            assert!(days.iter().all(|day| day.pairs.len() <= most));
            let fewest = (teams * (teams - 1) / 2).div_ceil(most);
            assert!(days.len() <= fewest + 1, "{teams} teams: {}", days.len());
        }
    }

    #[test]
    fn the_order_never_changes() {
        // A save draws the teams once, so a new order would move its matches.
        let days = round_robin(2, 2).match_days(4);
        let pairs: Vec<_> = days.into_iter().map(|day| day.pairs).collect();
        let first = [[(0, 3), (1, 2)], [(2, 0), (3, 1)], [(2, 3), (0, 1)]];
        let second = first.map(|day| day.map(|(a, b)| (b, a)));
        assert_eq!(pairs, [first, second].concat());
    }

    #[test]
    fn nobody_always_opens_the_day() {
        let days = round_robin(4, 1).match_days(8);
        let openers: Vec<(usize, usize)> = days.iter().map(|day| day.pairs[0]).collect();
        for team in 0..8 {
            let opens = openers.iter().filter(|(a, b)| [*a, *b].contains(&team));
            assert!(opens.count() <= 4, "{team}: {openers:?}");
        }
    }

    /// If this fails, the same seed gives another calendar (ADR 0013).
    #[test]
    fn the_same_stream_gives_the_same_draw() {
        let teams = ["a", "b", "c", "d"].map(|name| TeamId::new(name).unwrap());
        let draw = |seed| {
            let mut random = ChaCha8Rng::seed_from_u64(seed);
            let matches = round_robin(2, 1).draw(&teams, &mut random);
            let text = |Match { date, teams, .. }: Match| {
                format!("{} {} {}", date.day(), teams.0, teams.1).replace("team:", "")
            };
            matches.into_iter().map(text).collect::<Vec<_>>().join(", ")
        };
        assert_eq!(draw(1), "16 d c, 16 a b, 17 b d, 17 c a, 23 b c, 23 d a");
        assert_ne!(draw(1), draw(2));
    }

    #[test]
    fn too_few_teams_have_no_matches() {
        for teams in [0, 1] {
            assert_eq!(round_robin(4, 1).match_days(teams), []);
        }
    }
}
