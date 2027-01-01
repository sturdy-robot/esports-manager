// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use domain::{
    Date, Key, Lead, Play, Played, Score, Split, Stage, Stages, Standing, TeamId, TournamentId,
    standings,
};
use serde::Serialize;
use specta::Type;

use crate::tournaments::{number, split_on, stage_on};
use crate::{
    BrokenSave, KeptMatch, KeptTournament, Now, Save, SplitSummary, TeamSummary, TournamentSummary,
};

/// One tournament, as its page shows it. It has the stages of one split.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct TournamentPage {
    /// The tournament.
    pub tournament: TournamentSummary,
    /// The name of its region. An international event has none.
    pub region: Option<String>,
    /// Every team, by its id.
    pub teams: BTreeMap<String, TeamSummary>,
    /// The id of the user's team, which may play somewhere else.
    pub yours: String,
    /// The day it is in the game.
    pub today: String,
    /// The parts of its year, in order.
    pub splits: Vec<SplitSummary>,
    /// The key of the split that the page shows.
    pub split: String,
    /// The stages of that split, in order.
    pub stages: Vec<StageView>,
    /// The key of the stage in progress, or of the next one.
    pub stage: String,
}

/// A stage of a split.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct StageView {
    /// Its key, such as `regular`.
    pub key: String,
    /// What people call it.
    pub name: String,
    /// Its first day.
    pub starts: String,
    /// Its last day.
    pub ends: String,
    /// The table and the matches of a round robin. A bracket has none.
    pub round_robin: Option<RoundRobinView>,
}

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
}

/// How many matches the form of a team has.
const LAST: usize = 5;

/// The first match of a day starts at 13:00, and the others an hour apart.
const FIRST_HOUR: u8 = 13;

/// Shows one tournament, or nothing if there is none with this id. Without a
/// split, it shows the one in progress or the next one.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn tournament_page(
    save: &mut impl Save,
    id: &str,
    split: Option<&str>,
) -> Result<Option<TournamentPage>, BrokenSave> {
    let Ok(id) = id.parse::<TournamentId>() else {
        return Ok(None);
    };
    let now = save.now()?;
    let Some(kept) = save.tournament(&id)? else {
        return Ok(None);
    };
    let splits = &kept.tournament.splits;
    let chosen = match split {
        Some(wanted) => splits.iter().find(|(key, _)| key.to_string() == wanted),
        None => split_on(&kept.tournament, now.today),
    };
    let Some((key, split)) = chosen else {
        return Ok(None);
    };
    let matches = save.matches(&id, key)?;
    let mut teams = BTreeMap::new();
    for team in kept.tournament.teams.as_slice() {
        let (data, logo) = save.team(team)?;
        let summary = TeamSummary::new(team, &data, logo.as_ref());
        teams.insert(team.to_string(), summary);
    }
    let shown = Shown {
        id: &id,
        key,
        split,
        matches: &matches,
    };
    Ok(shown.page(&kept, teams, &now))
}

/// The split that the page shows.
struct Shown<'a> {
    id: &'a TournamentId,
    key: &'a Key,
    split: &'a Split,
    matches: &'a [KeptMatch],
}

impl Shown<'_> {
    fn page(
        &self,
        kept: &KeptTournament,
        teams: BTreeMap<String, TeamSummary>,
        now: &Now,
    ) -> Option<TournamentPage> {
        let KeptTournament {
            tournament,
            region,
            logo,
        } = kept;
        let (stage, _) = stage_on(self.split, now.today)?;
        let everyone = tournament.teams.as_slice();
        let stages = self.split.stages.all().iter();
        Some(TournamentPage {
            tournament: TournamentSummary::new(self.id, tournament, logo.clone()),
            region: region.as_ref().map(|region| region.name.to_string()),
            teams,
            yours: now.team.to_string(),
            today: now.today.to_string(),
            splits: tournament
                .splits
                .iter()
                .filter_map(|(key, split)| SplitSummary::new(key, split))
                .collect(),
            split: self.key.to_string(),
            stages: stages
                .filter_map(|(key, stage)| self.stage(key, stage, everyone))
                .collect(),
            stage: stage.to_string(),
        })
    }

    fn stage(&self, key: &Key, stage: &Stage, everyone: &[TeamId]) -> Option<StageView> {
        let span = self.split.stages.span(key)?;
        let matches = self.matches.iter().filter(|one| one.stage == *key);
        let matches: Vec<&KeptMatch> = matches.collect();
        let round_robin = match &stage.play {
            Play::RoundRobin(round_robin) => Some(RoundRobinView {
                best_of: round_robin.best_of.games(),
                table: table(&self.split.stages, key, everyone, &matches),
                days: match_days(&matches),
            }),
            Play::Bracket(_) => None,
        };
        Some(StageView {
            key: key.to_string(),
            name: stage.name.to_string(),
            starts: span.starts.to_string(),
            ends: span.ends.to_string(),
            round_robin,
        })
    }
}

fn table(
    stages: &Stages,
    stage: &Key,
    everyone: &[TeamId],
    matches: &[&KeptMatch],
) -> Vec<TableGroup> {
    let plays = |team: &TeamId| {
        let mut teams = matches.iter().map(|one| &one.game.teams);
        teams.any(|(first, second)| first == team || second == team)
    };
    let teams: Vec<TeamId> = everyone
        .iter()
        .filter(|team| plays(team))
        .cloned()
        .collect();
    let played: Vec<Played> = matches
        .iter()
        .filter_map(|one| {
            Some(Played {
                teams: one.game.teams.clone(),
                score: one.score?,
            })
        })
        .collect();
    let table = standings(&teams, &played);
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
fn match_days(matches: &[&KeptMatch]) -> Vec<MatchDayView> {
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
                    .map(|(hour, one)| match_view(hour, one))
                    .collect(),
            })
        })
        .collect()
}

fn match_view(hour: u8, one: &KeptMatch) -> MatchView {
    let (first, second) = &one.game.teams;
    MatchView {
        first: first.to_string(),
        second: second.to_string(),
        hour,
        score: one.score.map(Score::games),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use domain::{BestOf, Match, Name, Region, Score, Tag, Team, Tournament};

    use super::{
        LeadsTo, MatchDayView, MatchView, MorePlaces, TableLine, TournamentPage, tournament_page,
    };
    use crate::save::fake::{Broken, OneTeam, broken};
    use crate::test_world::{content, cup, key, knockout};
    use crate::{KeptMatch, KeptTournament};

    const TEAMS: [&str; 3] = ["team:us", "team:strong", "team:weak"];

    /// Who plays on which day, and how many games each won.
    type Game<'a> = (&'a str, &'a str, &'a str, Option<(u8, u8)>);

    fn save(tournament: Tournament, games: &[Game<'_>]) -> OneTeam {
        let rival = |id: &str| {
            let team = Team {
                name: Name::new(id).unwrap(),
                tag: Tag::new("TM").unwrap(),
                region: "region:brazil".parse().unwrap(),
            };
            (id.parse().unwrap(), team)
        };
        let best_of = BestOf::new(1).unwrap();
        let matches = games.iter().map(|(day, first, second, score)| KeptMatch {
            stage: key("all"),
            game: Match {
                date: day.parse().unwrap(),
                best_of,
                teams: (first.parse().unwrap(), second.parse().unwrap()),
            },
            score: score.and_then(|(first, second)| Score::new(best_of, first, second)),
        });
        let kept = KeptTournament {
            tournament,
            region: Some(Region {
                name: Name::new("Brazil").unwrap(),
            }),
            logo: None,
        };
        let mut save = OneTeam::us(None, content([])).on("2027-01-23");
        save.tournaments = BTreeMap::from([("tournament:cup".parse().unwrap(), kept)]);
        save.rivals = BTreeMap::from([rival("team:strong"), rival("team:weak")]);
        save.matches = matches.collect();
        save
    }

    const GAMES: [Game<'_>; 3] = [
        ("2027-01-16", "team:weak", "team:us", Some((1, 0))),
        ("2027-01-16", "team:strong", "team:us", Some((1, 0))),
        ("2027-01-23", "team:weak", "team:strong", None),
    ];

    fn page(tournament: Tournament, games: &[Game<'_>]) -> TournamentPage {
        let page = tournament_page(&mut save(tournament, games), "tournament:cup", None);
        page.unwrap().unwrap()
    }

    #[test]
    fn a_page_has_every_team_and_split() {
        let page = page(cup(TEAMS), &GAMES);
        assert_eq!(page.tournament.name, "Cup");
        assert_eq!(page.region.as_deref(), Some("Brazil"));
        assert_eq!(page.teams.keys().collect::<Vec<_>>(), {
            let mut teams = TEAMS;
            teams.sort_unstable();
            teams
        });
        assert_eq!(page.teams["team:us"].name, "Us");
        assert_eq!(page.yours, "team:us");
        assert_eq!(page.today, "2027-01-23");
        let splits: Vec<&str> = page.splits.iter().map(|split| &*split.key).collect();
        assert_eq!(
            (splits, &*page.split, &*page.stage),
            (vec!["one", "two"], "one", "all")
        );
        let stages: Vec<(&str, &str, &str, bool)> = page
            .stages
            .iter()
            .map(|stage| {
                (
                    &*stage.name,
                    &*stage.starts,
                    &*stage.ends,
                    stage.round_robin.is_some(),
                )
            })
            .collect();
        let expected = [
            ("All", "2027-01-16", "2027-01-30", true),
            ("Best", "2027-03-06", "2027-03-06", true),
            ("Final", "2027-03-20", "2027-03-20", false),
        ];
        assert_eq!(stages, expected);
    }

    #[test]
    fn a_page_shows_another_split_when_asked() {
        let mut save = save(cup(TEAMS), &[]);
        let mut page = |split| tournament_page(&mut save, "tournament:cup", Some(split)).unwrap();
        assert_eq!(page("two").unwrap().split, "two");
        assert_eq!(page("three"), None);
    }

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
        let page = page(cup(TEAMS), &games);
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

    #[test]
    fn a_tournament_that_is_not_there_has_no_page() {
        let mut save = save(cup(TEAMS), &[]);
        for id in ["tournament:none", "cup"] {
            assert_eq!(tournament_page(&mut save, id, None), Ok(None));
        }
        let broken_page = tournament_page(&mut Broken, "tournament:cup", None);
        assert_eq!(broken_page, Err(broken()));
    }
}
