// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The table and the match days of a round robin.

use domain::{Date, Key, Lead, RoundRobin, Score, Stages, Standing, TeamId};
use serde::Serialize;
use specta::Type;

use crate::tournaments::number;
use crate::{KeptMatch, draw};

/// A round robin.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct RoundRobinView {
    /// How long each match is.
    pub best_of: u8,
    /// The table, from the first place down. Places that lead to the same stage
    /// are together.
    pub table: Vec<TableGroup>,
    /// The match days, in order. There are none until the teams are known.
    pub days: Vec<MatchDayView>,
}

/// Places that lead to the same stage.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct TableGroup {
    /// The stage, or nothing if the split is over for these teams.
    pub leads_to: Option<LeadsTo>,
    /// The places, in order.
    pub lines: Vec<TableLine>,
}

/// The stage that some places lead to.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct LeadsTo {
    /// What people call it.
    pub stage: String,
    /// How many of these teams, from the first one, skip its first round.
    pub skip: u32,
    /// Where its best teams go, unless it is the last stage.
    pub more: Option<MorePlaces>,
}

/// Places in a later stage that teams can still win.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct MorePlaces {
    /// How many.
    pub count: u32,
    /// What people call the later stage.
    pub stage: String,
}

/// One team in a table.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct TableLine {
    /// The place, from 1.
    pub place: u32,
    /// The team's id.
    pub team: String,
    /// How many matches it won.
    pub won: u32,
    /// How many matches it lost.
    pub lost: u32,
    /// Whether it won each of its last five matches, from the oldest.
    pub last: Vec<bool>,
}

/// The matches of one day.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct MatchDayView {
    /// Which match day it is, from 1.
    pub number: u32,
    /// The day.
    pub day: String,
    /// Its matches, in order.
    pub matches: Vec<MatchView>,
}

/// One match.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct MatchView {
    /// The id of the team that comes first.
    pub first: String,
    /// The id of the other team.
    pub second: String,
    /// The hour it starts, such as 13.
    pub hour: u8,
    /// How many games each won, if it is over.
    pub score: Option<(u8, u8)>,
    /// Whether it is a single game that only decides a tie.
    pub is_deciding: bool,
}

/// How many matches the form of a team has.
pub(crate) const LAST: usize = 5;

/// The first match of a day starts at 13:00, and the others an hour apart.
const FIRST_HOUR: u8 = 13;

impl RoundRobinView {
    /// `matches` are the ones of this stage, in the order of their days.
    pub(crate) fn new(
        round_robin: &RoundRobin,
        stages: &Stages,
        stage: &Key,
        everyone: &[TeamId],
        matches: &[&KeptMatch],
    ) -> Self {
        Self {
            best_of: round_robin.best_of.games(),
            table: table(round_robin, stages, stage, everyone, matches),
            days: match_days(round_robin, everyone, matches),
        }
    }

    /// How a team is doing.
    pub(crate) fn line(&self, team: &str) -> Option<&TableLine> {
        self.lines().find(|line| line.team == team)
    }

    /// The place of a team. Before the first result, the order means nothing.
    pub(crate) fn place(&self, team: &str) -> Option<u32> {
        let has_begun = self.lines().any(|line| !line.last.is_empty());
        let line = self.line(team)?;
        has_begun.then_some(line.place)
    }

    fn lines(&self) -> impl Iterator<Item = &TableLine> {
        self.table.iter().flat_map(|group| &group.lines)
    }
}

fn table(
    round_robin: &RoundRobin,
    stages: &Stages,
    stage: &Key,
    everyone: &[TeamId],
    matches: &[&KeptMatch],
) -> Vec<TableGroup> {
    let teams = playing(everyone, matches);
    let table = draw::table(round_robin, &teams, matches);
    let places: Vec<(usize, Option<Lead<'_>>, &Standing)> = (1..)
        .zip(&table)
        .map(|(place, standing)| (place, stages.lead(stage, place), standing))
        .collect();
    places
        .chunk_by(|(_, one, _), (_, other, _)| {
            one.map(|lead| lead.key) == other.map(|lead| lead.key)
        })
        .map(|group| TableGroup {
            leads_to: leads_to(stages, group),
            lines: group
                .iter()
                .map(|(place, _, standing)| line(*place, standing))
                .collect(),
        })
        .collect()
}

/// The teams that play in a stage. Those of other tournaments come last.
fn playing(everyone: &[TeamId], matches: &[&KeptMatch]) -> Vec<TeamId> {
    let plays = |team: &TeamId| {
        let mut teams = matches.iter().map(|one| &one.game.teams);
        teams.any(|(first, second)| first == team || second == team)
    };
    let mut teams = draw::with_arrivals(everyone, matches.iter().copied());
    teams.retain(plays);
    teams
}

/// Every place of the group leads to the same stage, or to none.
fn leads_to(stages: &Stages, group: &[(usize, Option<Lead<'_>>, &Standing)]) -> Option<LeadsTo> {
    let leads = || group.iter().filter_map(|(_, lead, _)| *lead);
    let Lead { key, stage, .. } = leads().next()?;
    // The best team of that stage says where its teams go.
    let more = stages.lead(key, 1).map(|next| MorePlaces {
        count: number(stages.go_on(key)),
        stage: next.stage.name.to_string(),
    });
    Some(LeadsTo {
        stage: stage.name.to_string(),
        skip: number(leads().take_while(Lead::skips_a_round).count()),
        more,
    })
}

fn line(place: usize, standing: &Standing) -> TableLine {
    let recent = standing.won.len().saturating_sub(LAST);
    TableLine {
        place: number(place),
        team: standing.team.to_string(),
        won: number(standing.wins()),
        lost: number(standing.losses()),
        last: standing.won.iter().skip(recent).copied().collect(),
    }
}

/// The matches of a stage are in the order of their days.
fn match_days(
    round_robin: &RoundRobin,
    everyone: &[TeamId],
    matches: &[&KeptMatch],
) -> Vec<MatchDayView> {
    let count = round_robin.match_count(playing(everyone, matches).len());
    let days = matches.chunk_by(|one, other| one.game.date == other.game.date);
    (1..)
        .zip(days)
        .filter_map(|(day, matches)| {
            let date: Date = matches.first()?.game.date;
            Some(MatchDayView {
                number: day,
                day: date.to_string(),
                matches: (FIRST_HOUR..)
                    .zip(matches)
                    .map(|(hour, one)| match_view(hour, one, usize::from(one.number) > count))
                    .collect(),
            })
        })
        .collect()
}

fn match_view(hour: u8, one: &KeptMatch, is_deciding: bool) -> MatchView {
    let (first, second) = &one.game.teams;
    MatchView {
        first: first.to_string(),
        second: second.to_string(),
        hour,
        score: one.score.map(Score::games),
        is_deciding,
    }
}

#[cfg(test)]
mod tests {
    use super::{LeadsTo, MatchDayView, MatchView, MorePlaces, TableLine};
    use crate::test_world::played_cup::{GAMES, TEAMS, page};
    use crate::test_world::{cup, knockout, league};

    // spec: COMP-005
    #[test]
    fn a_table_is_split_by_where_places_lead() {
        let page = page(cup(TEAMS), &GAMES);
        let table = &page.stages[0].round_robin.as_ref().unwrap().table;
        let leads = LeadsTo {
            stage: "Best".to_owned(),
            skip: 0,
            more: Some(MorePlaces {
                count: 2,
                stage: "Final".to_owned(),
            }),
        };
        assert_eq!(table.len(), 2);
        assert_eq!(table[0].leads_to, Some(leads));
        assert_eq!(table[1].leads_to, None);
        let line = |place, team: &str, won, lost, last: &[bool]| TableLine {
            place,
            team: team.to_owned(),
            won,
            lost,
            last: last.to_vec(),
        };
        assert_eq!(
            table[0].lines,
            [
                line(1, "team:strong", 1, 0, &[true]),
                line(2, "team:weak", 1, 0, &[true])
            ]
        );
        assert_eq!(table[1].lines, [line(3, "team:us", 0, 2, &[false, false])]);
    }

    #[test]
    fn a_table_says_who_skips_the_first_round() {
        let page = page(knockout(TEAMS), &GAMES);
        let table = &page.stages[0].round_robin.as_ref().unwrap().table;
        let leads = LeadsTo {
            stage: "Final".to_owned(),
            skip: 1,
            more: None,
        };
        assert_eq!(table.len(), 1);
        assert_eq!(table[0].leads_to, Some(leads));
    }

    #[test]
    fn a_team_without_matches_in_a_stage_is_not_in_its_table() {
        let page = page(cup(TEAMS), &GAMES[1..2]);
        let table = &page.stages[0].round_robin.as_ref().unwrap().table;
        let lines = table.iter().flat_map(|group| &group.lines);
        let teams: Vec<&str> = lines.map(|line| &*line.team).collect();
        assert_eq!(teams, ["team:strong", "team:us"]);
    }

    #[test]
    fn a_table_has_only_the_last_five_matches() {
        let game = |first| {
            (
                "2027-01-16",
                "team:us",
                "team:weak",
                Some((first, 1 - first)),
            )
        };
        let games = [0, 1, 1, 0, 1, 1, 0].map(game);
        let page = page(league(TEAMS, 7, 1), &games);
        let table = &page.stages[0].round_robin.as_ref().unwrap().table;
        assert_eq!(table[0].lines[0].won, 4);
        assert_eq!(table[0].lines[0].last, [true, false, true, true, false]);
    }

    #[test]
    fn matches_are_together_by_day() {
        let page = page(cup(TEAMS), &GAMES);
        let round_robin = page.stages[0].round_robin.as_ref().unwrap();
        assert_eq!(round_robin.best_of, 3);
        let game = |first: &str, second: &str, hour, score| MatchView {
            first: first.to_owned(),
            second: second.to_owned(),
            hour,
            score,
            is_deciding: false,
        };
        let expected = [
            MatchDayView {
                number: 1,
                day: "2027-01-16".to_owned(),
                matches: vec![
                    game("team:weak", "team:us", 13, Some((1, 0))),
                    game("team:strong", "team:us", 14, Some((1, 0))),
                ],
            },
            MatchDayView {
                number: 2,
                day: "2027-01-23".to_owned(),
                matches: vec![game("team:weak", "team:strong", 13, None)],
            },
        ];
        assert_eq!(round_robin.days, expected);
        let later = page.stages[1].round_robin.as_ref().unwrap();
        assert_eq!((&later.table, &later.days), (&Vec::new(), &Vec::new()));
    }
}
