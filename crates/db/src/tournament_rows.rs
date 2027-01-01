// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rows of tournaments and their matches. They follow the rules of `rows`.

use app::Svg;
use diesel::prelude::*;
use diesel::sqlite::Sqlite;
use domain::{
    BestOf, Count, Date, Key, Match, Name, Places, Play, RegionId, RoundRobin, Score, Split, Stage,
    Tournament, TournamentId, Weekday, Weekdays,
};

use crate::SaveError;
use crate::rows::{bad, id, name};
use crate::schema::{
    matches, round_robin_days, round_robins, splits, stage_sources, stages, tournament_teams,
    tournaments,
};

pub(crate) fn key(text: &str, of: &str) -> Result<Key, SaveError> {
    Key::new(text).ok_or_else(|| bad(text, "key", of))
}

pub(crate) fn date(text: &str, of: &str) -> Result<Date, SaveError> {
    text.parse().map_err(|_| bad(text, "date", of))
}

pub(crate) fn count(number: i32, what: &'static str, of: &str) -> Result<Count, SaveError> {
    Count::new(number.into()).ok_or_else(|| bad(&number, what, of))
}

pub(crate) fn best_of(games: i32, of: &str) -> Result<BestOf, SaveError> {
    BestOf::new(games.into()).ok_or_else(|| bad(&games, "length of a match", of))
}

fn score(best_of: BestOf, (first, second): (i32, i32), of: &str) -> Result<Score, SaveError> {
    let games = u8::try_from(first).ok().zip(u8::try_from(second).ok());
    games
        .and_then(|(first, second)| Score::new(best_of, first, second))
        .ok_or_else(|| bad(&format!("{first}-{second}"), "score of a match", of))
}

fn number(count: Count) -> i32 {
    // A count is never more than 64.
    i32::try_from(count.get()).unwrap_or(i32::MAX)
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = tournaments, check_for_backend(Sqlite))]
pub(crate) struct TournamentRow {
    id: String,
    name: String,
    full_name: Option<String>,
    region: Option<String>,
    logo: Option<String>,
}

/// What a tournament has besides its teams and splits.
pub(crate) struct Title {
    pub(crate) name: Name,
    pub(crate) full_name: Option<Name>,
    pub(crate) region: Option<RegionId>,
    pub(crate) logo: Option<Svg>,
}

impl TournamentRow {
    /// The genders, the teams and the splits are not here, because each has its
    /// own row.
    pub(crate) fn new(id: &TournamentId, tournament: &Tournament, logo: Option<&Svg>) -> Self {
        let Tournament {
            name,
            full_name,
            genders: _,
            region,
            teams: _,
            splits: _,
        } = tournament;
        Self {
            id: id.to_string(),
            name: name.to_string(),
            full_name: full_name.as_ref().map(ToString::to_string),
            region: region.as_ref().map(ToString::to_string),
            logo: logo.map(|Svg(text)| text.clone()),
        }
    }

    pub(crate) fn read(self) -> Result<Title, SaveError> {
        let of = &self.id;
        let full_name = self.full_name.as_ref().map(|full| name(full, of));
        let region = self.region.as_ref().map(|region| id(region, "region", of));
        Ok(Title {
            name: name(&self.name, of)?,
            full_name: full_name.transpose()?,
            region: region.transpose()?,
            logo: self.logo.map(Svg),
        })
    }
}

#[derive(Insertable)]
#[diesel(table_name = tournament_teams)]
pub(crate) struct TournamentTeamRow {
    pub(crate) tournament: String,
    pub(crate) place: i32,
    pub(crate) team: String,
}

#[derive(Insertable)]
#[diesel(table_name = splits)]
pub(crate) struct NewSplitRow {
    tournament: String,
    place: i32,
    key: String,
    name: String,
}

impl NewSplitRow {
    pub(crate) fn new(tournament: &TournamentId, place: i32, key: &Key, split: &Split) -> Self {
        let Split { name, stages: _ } = split;
        Self {
            tournament: tournament.to_string(),
            place,
            key: key.to_string(),
            name: name.to_string(),
        }
    }
}

#[derive(Queryable, Selectable)]
#[diesel(table_name = splits, check_for_backend(Sqlite))]
pub(crate) struct SplitRow {
    pub(crate) id: i32,
    pub(crate) key: String,
    pub(crate) name: String,
}

const ROUND_ROBIN: &str = "round_robin";
const BRACKET: &str = "bracket";

/// How a stage is played, before its own tables are read.
pub(crate) enum StageKind {
    RoundRobin,

    Bracket,
}

#[derive(Insertable)]
#[diesel(table_name = stages)]
pub(crate) struct NewStageRow {
    split: i32,
    place: i32,
    key: String,
    name: String,
    kind: &'static str,
}

impl NewStageRow {
    /// The teams and the matches are not here, because each has its own row.
    pub(crate) fn new(split: i32, place: i32, key: &Key, stage: &Stage) -> Self {
        let Stage {
            name,
            entrants: _,
            play,
        } = stage;
        Self {
            split,
            place,
            key: key.to_string(),
            name: name.to_string(),
            kind: match play {
                Play::RoundRobin(_) => ROUND_ROBIN,
                Play::Bracket(_) => BRACKET,
            },
        }
    }
}

#[derive(Queryable, Selectable)]
#[diesel(table_name = stages, check_for_backend(Sqlite))]
pub(crate) struct StageRow {
    pub(crate) id: i32,
    pub(crate) key: String,
    pub(crate) name: String,
    kind: String,
}

impl StageRow {
    pub(crate) fn kind(&self, of: &str) -> Result<StageKind, SaveError> {
        match self.kind.as_str() {
            ROUND_ROBIN => Ok(StageKind::RoundRobin),
            BRACKET => Ok(StageKind::Bracket),
            kind => Err(bad(kind, "kind", of)),
        }
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = stage_sources, check_for_backend(Sqlite))]
pub(crate) struct SourceRow {
    stage: i32,
    place: i32,
    source: String,
    best: i32,
    worst: i32,
}

impl SourceRow {
    pub(crate) fn new(stage: i32, place: i32, places: &Places) -> Self {
        let Places {
            stage: source,
            from,
            to,
        } = places;
        Self {
            stage,
            place,
            source: source.to_string(),
            best: number(*from),
            worst: number(*to),
        }
    }

    pub(crate) fn read(&self, of: &str) -> Result<Places, SaveError> {
        Ok(Places {
            stage: key(&self.source, of)?,
            from: count(self.best, "best place", of)?,
            to: count(self.worst, "worst place", of)?,
        })
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = round_robins, check_for_backend(Sqlite))]
pub(crate) struct RoundRobinRow {
    stage: i32,
    starts: String,
    matches_a_day: i32,
    times: i32,
    best_of: i32,
}

impl RoundRobinRow {
    /// The days of the week are not here, because each has its own row.
    pub(crate) fn new(stage: i32, round_robin: &RoundRobin) -> Self {
        let RoundRobin {
            starts,
            days: _,
            matches_a_day,
            times,
            best_of,
        } = round_robin;
        Self {
            stage,
            starts: starts.to_string(),
            matches_a_day: number(*matches_a_day),
            times: number(*times),
            best_of: best_of.games().into(),
        }
    }

    pub(crate) fn read(&self, days: Weekdays, of: &str) -> Result<RoundRobin, SaveError> {
        Ok(RoundRobin {
            starts: date(&self.starts, of)?,
            days,
            matches_a_day: count(self.matches_a_day, "number of matches in a day", of)?,
            times: count(self.times, "number of meetings", of)?,
            best_of: best_of(self.best_of, of)?,
        })
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = round_robin_days, check_for_backend(Sqlite))]
pub(crate) struct WeekdayRow {
    stage: i32,
    weekday: i32,
}

impl WeekdayRow {
    pub(crate) fn new(stage: i32, day: Weekday) -> Self {
        Self {
            stage,
            weekday: day.to_monday_one_offset().into(),
        }
    }

    pub(crate) fn read(&self, of: &str) -> Result<Weekday, SaveError> {
        let day = i8::try_from(self.weekday).ok();
        day.and_then(|day| Weekday::from_monday_one_offset(day).ok())
            .ok_or_else(|| bad(&self.weekday, "day of the week", of))
    }
}

#[derive(Insertable)]
#[diesel(table_name = matches)]
pub(crate) struct NewMatchRow {
    stage: i32,
    season: i32,
    number: i32,
    date: String,
    best_of: i32,
    first_team: String,
    second_team: String,
}

impl NewMatchRow {
    pub(crate) fn new(stage: i32, season: u16, number: u16, one: &Match) -> Self {
        let Match {
            date,
            best_of,
            teams: (first, second),
        } = one;
        Self {
            stage,
            season: season.into(),
            number: number.into(),
            date: date.to_string(),
            best_of: best_of.games().into(),
            first_team: first.to_string(),
            second_team: second.to_string(),
        }
    }
}

/// Which match of a stage it is.
#[derive(Queryable, Selectable)]
#[diesel(table_name = matches, check_for_backend(Sqlite))]
pub(crate) struct NumberRow {
    season: i32,
    number: i32,
}

impl NumberRow {
    /// The season and the number.
    pub(crate) fn read(&self, of: &str) -> Result<(u16, u16), SaveError> {
        let small = |number: i32, what| {
            let small = u16::try_from(number).ok().filter(|number| *number > 0);
            small.ok_or_else(|| bad(&number, what, of))
        };
        Ok((
            small(self.season, "season of a match")?,
            small(self.number, "number of a match")?,
        ))
    }
}

#[derive(Queryable, Selectable)]
#[diesel(table_name = matches, check_for_backend(Sqlite))]
pub(crate) struct MatchRow {
    date: String,
    best_of: i32,
    first_team: String,
    second_team: String,
    first_games: Option<i32>,
    second_games: Option<i32>,
}

impl MatchRow {
    pub(crate) fn read(&self, of: &str) -> Result<(Match, Option<Score>), SaveError> {
        let game = Match {
            date: date(&self.date, of)?,
            best_of: best_of(self.best_of, of)?,
            teams: (
                id(&self.first_team, "team", of)?,
                id(&self.second_team, "team", of)?,
            ),
        };
        let score = self
            .first_games
            .zip(self.second_games)
            .map(|games| score(game.best_of, games, of));
        Ok((game, score.transpose()?))
    }
}
