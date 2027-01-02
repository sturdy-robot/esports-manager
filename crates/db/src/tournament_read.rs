// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use app::{DueMatch, KeptMatch, KeptTournament, MatchId};
use diesel::SqliteConnection;
use diesel::prelude::*;
use domain::{
    Bracket, Date, Entrants, Key, Keyed, Match, Places, Play, Region, RoundRobin, Score, Seasons,
    Side, Split, SplitPart, Stage, Stages, TeamId, TeamList, Tournament, TournamentId, Weekday,
    Weekdays,
};

use crate::SaveError;
use crate::bracket_rows::{BracketMatchRow, BracketPlaceRow};
use crate::genders;
use crate::rows::{bad, id, name};
use crate::schema::{
    bracket_matches, bracket_places, matches, next_season_sources, regions, round_robin_days,
    round_robins, splits, stage_sources, stages, tournament_teams, tournaments,
};
use crate::source_rows::{NextSeasonRow, SourceRow};
use crate::tournament_rows::{
    MatchRow, NumberRow, RoundRobinRow, SplitRow, StageKind, StageRow, Title, TournamentRow,
    WeekdayRow, date, key,
};

/// Every tournament in one season.
pub(crate) fn tournaments(
    connection: &mut SqliteConnection,
    seasons: Seasons,
    season: u16,
) -> Result<BTreeMap<TournamentId, KeptTournament>, SaveError> {
    let ids: Vec<String> = tournaments::table
        .select(tournaments::id)
        .load(connection)?;
    let mut all = BTreeMap::new();
    for text in &ids {
        let id = id(text, "tournament", "the save")?;
        if let Some(kept) = tournament(connection, &id, seasons, season)? {
            all.insert(id, kept);
        }
    }
    Ok(all)
}

/// The matches of a split in one season.
pub(crate) fn matches(
    connection: &mut SqliteConnection,
    tournament: &TournamentId,
    split: &Key,
    season: u16,
) -> Result<Vec<KeptMatch>, SaveError> {
    let of = format!("{tournament}/{split}");
    let rows: Vec<(String, NumberRow, MatchRow)> = matches::table
        .inner_join(stages::table.inner_join(splits::table))
        .filter(splits::tournament.eq(tournament.to_string()))
        .filter(splits::key.eq(split.to_string()))
        .filter(matches::season.eq(i32::from(season)))
        .order((stages::place, matches::number))
        .select((stages::key, NumberRow::as_select(), MatchRow::as_select()))
        .load(connection)?;
    rows.iter()
        .map(|(stage, number, row)| {
            let (_, number) = number.read(&of)?;
            let (game, score) = row.read(&of)?;
            Ok(KeptMatch {
                stage: key(stage, &of)?,
                number,
                game,
                score,
            })
        })
        .collect()
}

/// The matches of one day that nobody has played yet.
pub(crate) fn due_on(
    connection: &mut SqliteConnection,
    day: Date,
) -> Result<Vec<DueMatch>, SaveError> {
    let rows: Vec<(String, String, String, NumberRow, MatchRow)> = matches::table
        .inner_join(stages::table.inner_join(splits::table))
        .filter(matches::date.eq(day.to_string()))
        .filter(matches::first_games.is_null())
        .order((
            splits::tournament,
            splits::place,
            stages::place,
            matches::number,
        ))
        .select((
            splits::tournament,
            splits::key,
            stages::key,
            NumberRow::as_select(),
            MatchRow::as_select(),
        ))
        .load(connection)?;
    rows.iter()
        .map(|(tournament, split, stage, number, row)| {
            let of = format!("{tournament}/{split}");
            let id = match_id((tournament, split, stage), number)?;
            let (game, _) = row.read(&of)?;
            Ok(DueMatch { id, game })
        })
        .collect()
}

/// Which match is in this row.
pub(crate) fn match_at(connection: &mut SqliteConnection, row: i32) -> Result<MatchId, SaveError> {
    let (tournament, split, stage, number): (String, String, String, NumberRow) = matches::table
        .find(row)
        .inner_join(stages::table.inner_join(splits::table))
        .select((
            splits::tournament,
            splits::key,
            stages::key,
            NumberRow::as_select(),
        ))
        .first(connection)?;
    match_id((&tournament, &split, &stage), &number)
}

fn match_id(
    (tournament, split, stage): (&str, &str, &str),
    number: &NumberRow,
) -> Result<MatchId, SaveError> {
    let of = format!("{tournament}/{split}");
    let (season, number) = number.read(&of)?;
    Ok(MatchId {
        tournament: id(tournament, "tournament", "a match")?,
        split: key(split, &of)?,
        stage: key(stage, &of)?,
        season,
        number,
    })
}

/// The last matches that a team played. The newest comes first.
pub(crate) fn last_results(
    connection: &mut SqliteConnection,
    team: &TeamId,
    most: u8,
) -> Result<Vec<(Match, Score)>, SaveError> {
    let team = team.to_string();
    let plays = matches::first_team
        .eq(&team)
        .or(matches::second_team.eq(&team));
    let rows: Vec<MatchRow> = matches::table
        .filter(plays)
        .filter(matches::first_games.is_not_null())
        .order((matches::date.desc(), matches::id.desc()))
        .limit(most.into())
        .select(MatchRow::as_select())
        .load(connection)?;
    rows.iter()
        .filter_map(|row| match row.read(&team) {
            Ok((game, score)) => score.map(|score| Ok((game, score))),
            Err(error) => Some(Err(error)),
        })
        .collect()
}

/// The day of the first match that a team hasn't played yet.
pub(crate) fn next_match_day(
    connection: &mut SqliteConnection,
    team: &TeamId,
) -> Result<Option<Date>, SaveError> {
    let id = team.to_string();
    let first: Option<String> = matches::table
        .filter(matches::first_games.is_null())
        .filter(matches::first_team.eq(&id).or(matches::second_team.eq(&id)))
        // Dates are written so that their texts have the same order.
        .order(matches::date)
        .select(matches::date)
        .first(connection)
        .optional()?;
    first.map(|text| date(&text, &id)).transpose()
}

/// One tournament with the teams and the days of a season, or nothing if the save
/// doesn't have it.
pub(crate) fn tournament(
    connection: &mut SqliteConnection,
    id: &TournamentId,
    seasons: Seasons,
    season: u16,
) -> Result<Option<KeptTournament>, SaveError> {
    let of = id.to_string();
    let row: Option<(TournamentRow, Option<String>)> = tournaments::table
        .left_join(regions::table)
        .filter(tournaments::id.eq(&of))
        .select((TournamentRow::as_select(), regions::name.nullable()))
        .first(connection)
        .optional()?;
    let Some((row, region_name)) = row else {
        return Ok(None);
    };
    let region_name = region_name.map(|text| name(&text, "the region of a tournament"));
    let Title {
        name,
        full_name,
        region,
        logo,
    } = row.read()?;
    let teams = teams(connection, &of, season)?;
    let rows: Vec<SplitRow> = splits::table
        .filter(splits::tournament.eq(&of))
        .order(splits::place)
        .select(SplitRow::as_select())
        .load(connection)?;
    let splits = rows
        .iter()
        .map(|row| split(connection, row, teams.as_slice().len(), &of))
        .collect::<Result<_, _>>()?;
    let tournament = Tournament {
        name,
        full_name,
        genders: genders::read(connection, &of)?,
        region,
        teams,
        splits: keyed(splits, "splits", &of)?,
        next_season: next_season(connection, &of)?,
    };
    Ok(Some(KeptTournament {
        tournament: tournament.moved(seasons.weeks_to(season)),
        region: region_name.transpose()?.map(|name| Region { name }),
        logo,
    }))
}

fn keyed<T>(things: Vec<(Key, T)>, what: &'static str, of: &str) -> Result<Keyed<T>, SaveError> {
    // The tables refuse a key that is there twice.
    Keyed::new(things).map_err(|_| bad("nothing", what, of))
}

/// Where the teams of the next season come from, unless the same ones play again.
fn next_season(
    connection: &mut SqliteConnection,
    tournament: &str,
) -> Result<Option<Vec<Places<SplitPart>>>, SaveError> {
    let rows: Vec<NextSeasonRow> = next_season_sources::table
        .filter(next_season_sources::tournament.eq(tournament))
        .order(next_season_sources::place)
        .select(NextSeasonRow::as_select())
        .load(connection)?;
    let sources: Vec<_> = rows
        .iter()
        .map(NextSeasonRow::read)
        .collect::<Result<_, _>>()?;
    Ok((!sources.is_empty()).then_some(sources))
}

fn teams(
    connection: &mut SqliteConnection,
    tournament: &str,
    season: u16,
) -> Result<TeamList, SaveError> {
    let rows: Vec<String> = tournament_teams::table
        .filter(tournament_teams::tournament.eq(tournament))
        .filter(tournament_teams::season.eq(i32::from(season)))
        .order(tournament_teams::place)
        .select(tournament_teams::team)
        .load(connection)?;
    let teams = rows
        .iter()
        .map(|team| id(team, "team", tournament))
        .collect::<Result<Vec<TeamId>, _>>()?;
    TeamList::new(teams).map_err(|team| bad(&team, "second place", tournament))
}

fn split(
    connection: &mut SqliteConnection,
    row: &SplitRow,
    teams: usize,
    tournament: &str,
) -> Result<(Key, Split), SaveError> {
    let of = format!("{tournament}/{}", row.key);
    let rows: Vec<StageRow> = stages::table
        .filter(stages::split.eq(row.id))
        .order(stages::place)
        .select(StageRow::as_select())
        .load(connection)?;
    let stages = rows
        .iter()
        .map(|row| stage(connection, row, &of))
        .collect::<Result<_, _>>()?;
    let stages = Stages::new(teams, keyed(stages, "stages", &of)?);
    let split = Split {
        name: name(&row.name, &of)?,
        stages: stages.map_err(|(stage, _)| bad(&stage, "stage", &of))?,
    };
    Ok((key(&row.key, tournament)?, split))
}

fn stage(
    connection: &mut SqliteConnection,
    row: &StageRow,
    split: &str,
) -> Result<(Key, Stage), SaveError> {
    let of = format!("{split}/{}", row.key);
    let sources: Vec<SourceRow> = stage_sources::table
        .filter(stage_sources::stage.eq(row.id))
        .order(stage_sources::place)
        .select(SourceRow::as_select())
        .load(connection)?;
    let sources = sources
        .iter()
        .map(|source| source.read(&of))
        .collect::<Result<Vec<Places>, _>>()?;
    let stage = Stage {
        name: name(&row.name, &of)?,
        entrants: if sources.is_empty() {
            Entrants::Everyone
        } else {
            Entrants::From(sources)
        },
        play: match row.kind(&of)? {
            StageKind::RoundRobin => Play::RoundRobin(round_robin(connection, row.id, &of)?),
            StageKind::Bracket => Play::Bracket(bracket(connection, row.id, &of)?),
        },
    };
    Ok((key(&row.key, split)?, stage))
}

fn round_robin(
    connection: &mut SqliteConnection,
    stage: i32,
    of: &str,
) -> Result<RoundRobin, SaveError> {
    let days: Vec<WeekdayRow> = round_robin_days::table
        .filter(round_robin_days::stage.eq(stage))
        .select(WeekdayRow::as_select())
        .load(connection)?;
    let days = days
        .iter()
        .map(|day| day.read(of))
        .collect::<Result<Vec<Weekday>, _>>()?;
    let days = Weekdays::new(days).ok_or_else(|| bad("nothing", "days of the week", of))?;
    let row: RoundRobinRow = round_robins::table
        .find(stage)
        .select(RoundRobinRow::as_select())
        .first(connection)?;
    row.read(days, of)
}

fn bracket(connection: &mut SqliteConnection, stage: i32, of: &str) -> Result<Bracket, SaveError> {
    let rows: Vec<BracketMatchRow> = bracket_matches::table
        .filter(bracket_matches::stage.eq(stage))
        .order(bracket_matches::place)
        .select(BracketMatchRow::as_select())
        .load(connection)?;
    let matches = rows
        .iter()
        .map(|row| row.read(of))
        .collect::<Result<_, _>>()?;
    let places: Vec<BracketPlaceRow> = bracket_places::table
        .filter(bracket_places::stage.eq(stage))
        .order(bracket_places::place)
        .select(BracketPlaceRow::as_select())
        .load(connection)?;
    Ok(Bracket {
        matches: keyed(matches, "matches", of)?,
        ranking: places
            .iter()
            .map(|row| row.read(of))
            .collect::<Result<Vec<Side>, _>>()?,
    })
}
