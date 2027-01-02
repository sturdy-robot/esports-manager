// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use app::{DueMatch, FIRST_SEASON, MatchId, NewSeason, Svg};
use diesel::prelude::*;
use diesel::{SqliteConnection, insert_into};
use domain::{
    Bracket, Entrants, Key, Play, RoundRobin, Score, Split, Stage, TeamList, Tournament,
    TournamentId,
};

use crate::SaveError;
use crate::bracket_rows::{BracketMatchRow, BracketPlaceRow};
use crate::genders;
use crate::schema::{
    bracket_matches, bracket_places, matches, next_season_sources, round_robin_days, round_robins,
    splits, stage_sources, stages, tournament_teams, tournaments,
};
use crate::source_rows::{NextSeasonRow, SourceRow};
use crate::tournament_rows::{
    NewMatchRow, NewSplitRow, NewStageRow, RoundRobinRow, TournamentRow, TournamentTeamRow,
    WeekdayRow,
};

pub(crate) fn tournament(
    connection: &mut SqliteConnection,
    id: &TournamentId,
    tournament: &Tournament,
    logo: Option<&Svg>,
) -> Result<(), SaveError> {
    insert_into(tournaments::table)
        .values(TournamentRow::new(id, tournament, logo))
        .execute(connection)?;
    genders::write(connection, &id.to_string(), &tournament.genders)?;
    teams(connection, id, FIRST_SEASON, &tournament.teams)?;
    let next = tournament.next_season.iter().flatten();
    let next: Vec<NextSeasonRow> = (1..)
        .zip(next)
        .map(|(place, places)| NextSeasonRow::new(id, place, places))
        .collect();
    insert_into(next_season_sources::table)
        .values(next)
        .execute(connection)?;
    for (place, (key, split)) in (1..).zip(tournament.splits.iter()) {
        let row = NewSplitRow::new(id, place, key, split);
        stages_of(connection, row, split)?;
    }
    Ok(())
}

/// Who plays in a season of a tournament.
fn teams(
    connection: &mut SqliteConnection,
    tournament: &TournamentId,
    season: u16,
    teams: &TeamList,
) -> Result<(), SaveError> {
    let teams: Vec<TournamentTeamRow> = (1..)
        .zip(teams.as_slice())
        .map(|(place, team)| TournamentTeamRow {
            tournament: tournament.to_string(),
            season: season.into(),
            place,
            team: team.to_string(),
        })
        .collect();
    insert_into(tournament_teams::table)
        .values(teams)
        .execute(connection)?;
    Ok(())
}

/// Keeps who plays in a season that begins.
pub(crate) fn season(
    connection: &mut SqliteConnection,
    NewSeason { number, teams: all }: &NewSeason,
) -> Result<(), SaveError> {
    for (tournament, one) in all {
        teams(connection, tournament, *number, one)?;
    }
    Ok(())
}

fn stages_of(
    connection: &mut SqliteConnection,
    row: NewSplitRow,
    split: &Split,
) -> Result<(), SaveError> {
    let id: i32 = insert_into(splits::table)
        .values(row)
        .returning(splits::id)
        .get_result(connection)?;
    for (place, (key, one)) in (1..).zip(split.stages.all().iter()) {
        let row = NewStageRow::new(id, place, key, one);
        stage(connection, row, one)?;
    }
    Ok(())
}

fn stage(
    connection: &mut SqliteConnection,
    row: NewStageRow,
    stage: &Stage,
) -> Result<(), SaveError> {
    let id: i32 = insert_into(stages::table)
        .values(row)
        .returning(stages::id)
        .get_result(connection)?;
    let sources = match &stage.entrants {
        Entrants::Everyone => &[][..],
        Entrants::From(sources) => sources,
    };
    let sources: Vec<SourceRow> = (1..)
        .zip(sources)
        .map(|(place, places)| SourceRow::new(id, place, places))
        .collect();
    insert_into(stage_sources::table)
        .values(sources)
        .execute(connection)?;
    match &stage.play {
        Play::RoundRobin(one) => round_robin(connection, id, one),
        Play::Bracket(one) => bracket(connection, id, one),
    }
}

fn round_robin(
    connection: &mut SqliteConnection,
    stage: i32,
    round_robin: &RoundRobin,
) -> Result<(), SaveError> {
    insert_into(round_robins::table)
        .values(RoundRobinRow::new(stage, round_robin))
        .execute(connection)?;
    let days = round_robin.days.as_slice().iter();
    let days: Vec<WeekdayRow> = days.map(|day| WeekdayRow::new(stage, *day)).collect();
    insert_into(round_robin_days::table)
        .values(days)
        .execute(connection)?;
    Ok(())
}

fn bracket(
    connection: &mut SqliteConnection,
    stage: i32,
    bracket: &Bracket,
) -> Result<(), SaveError> {
    let Bracket { matches, ranking } = bracket;
    let matches: Vec<BracketMatchRow> = (1..)
        .zip(matches.iter())
        .map(|(place, (key, one))| BracketMatchRow::new(stage, place, key, one))
        .collect();
    insert_into(bracket_matches::table)
        .values(matches)
        .execute(connection)?;
    let places: Vec<BracketPlaceRow> = (1..)
        .zip(ranking)
        .map(|(place, side)| BracketPlaceRow::new(stage, place, side))
        .collect();
    insert_into(bracket_places::table)
        .values(places)
        .execute(connection)?;
    Ok(())
}

/// Keeps a match that nobody has played yet.
pub(crate) fn due(
    connection: &mut SqliteConnection,
    DueMatch { id, game }: &DueMatch,
) -> Result<(), SaveError> {
    let stage = stage_id(connection, &id.tournament, &id.split, &id.stage)?;
    insert_into(matches::table)
        .values(NewMatchRow::new(stage, id.season, id.number, game))
        .execute(connection)?;
    Ok(())
}

/// Keeps how a match ended.
pub(crate) fn result(
    connection: &mut SqliteConnection,
    id: &MatchId,
    score: Score,
) -> Result<(), SaveError> {
    let stage = stage_id(connection, &id.tournament, &id.split, &id.stage)?;
    let (first, second) = score.games();
    let one = matches::table
        .filter(matches::stage.eq(stage))
        .filter(matches::season.eq(i32::from(id.season)))
        .filter(matches::number.eq(i32::from(id.number)));
    let kept = diesel::update(one)
        .set((
            matches::first_games.eq(i32::from(first)),
            matches::second_games.eq(i32::from(second)),
        ))
        .execute(connection)?;
    if kept == 1 {
        Ok(())
    } else {
        Err(diesel::result::Error::NotFound.into())
    }
}

fn stage_id(
    connection: &mut SqliteConnection,
    tournament: &TournamentId,
    split: &Key,
    stage: &Key,
) -> Result<i32, SaveError> {
    Ok(stages::table
        .inner_join(splits::table)
        .filter(splits::tournament.eq(tournament.to_string()))
        .filter(splits::key.eq(split.to_string()))
        .filter(stages::key.eq(stage.to_string()))
        .select(stages::id)
        .first(connection)?)
}
