// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What happened in the games of each match.

use std::collections::BTreeMap;

use app::{GameRecords, MatchId};
use diesel::prelude::*;
use diesel::sqlite::Sqlite;
use domain::{Mark, TournamentId};
use moba::{Attempt, BadCall, GameRecord, Lead, PlayerRecord, TeamRecord};

use crate::SaveError;
use crate::rows::{bad, id};
use crate::schema::{matches, moba_game_players, moba_games, splits, stages};

#[derive(Queryable, Selectable)]
#[diesel(table_name = moba_games, check_for_backend(Sqlite))]
struct GameRow {
    id: i32,
    of_match: i32,
    minutes: i32,
    first_won: i32,
    first_lead: Option<i32>,
    first_lead_minute: Option<i32>,
    second_lead: Option<i32>,
    second_lead_minute: Option<i32>,
    call_minute: Option<i32>,
    call_attempt: Option<String>,
    call_gold: Option<i32>,
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = moba_game_players, check_for_backend(Sqlite))]
struct PlayerRow {
    game: i32,
    in_second: i32,
    place: i32,
    player: String,
    kills: i32,
    deaths: i32,
    assists: i32,
    multi_kill: Option<i32>,
    mark: String,
}

impl GameRow {
    fn read(&self, players: &[PlayerRow], of: &str) -> Result<GameRecord, SaveError> {
        let team = |lead: (Option<i32>, Option<i32>), in_second: i32| {
            let own = players
                .iter()
                .filter(|one| one.game == self.id && one.in_second == in_second);
            Ok::<_, SaveError>(TeamRecord {
                lead: read_lead(lead, of)?,
                players: own.map(PlayerRow::read).collect::<Result<_, _>>()?,
            })
        };
        Ok(GameRecord {
            minutes: number(self.minutes, "minutes", of)?,
            has_first_won: self.first_won != 0,
            teams: (
                team((self.first_lead, self.first_lead_minute), 0)?,
                team((self.second_lead, self.second_lead_minute), 1)?,
            ),
            bad_call: self.bad_call(of)?,
        })
    }

    fn bad_call(&self, of: &str) -> Result<Option<BadCall>, SaveError> {
        // The table has all of these or none.
        let (Some(minute), Some(attempt), Some(gold)) =
            (self.call_minute, &self.call_attempt, self.call_gold)
        else {
            return Ok(None);
        };
        let known = Attempt::ALL
            .into_iter()
            .find(|one| attempt_text(*one) == attempt);
        Ok(Some(BadCall {
            minute: number(minute, "minute", of)?,
            attempt: known.ok_or_else(|| bad(attempt, "attempt", of))?,
            gold: number(gold, "gold", of)?,
        }))
    }
}

impl PlayerRow {
    fn read(&self) -> Result<PlayerRecord, SaveError> {
        let of = &self.player;
        let mark = Mark::ALL
            .into_iter()
            .find(|mark| mark_text(*mark) == self.mark);
        let multi_kill = self.multi_kill.map(|size| number(size, "multi kill", of));
        Ok(PlayerRecord {
            player: id(of, "player", of)?,
            kills: number(self.kills, "kills", of)?,
            deaths: number(self.deaths, "deaths", of)?,
            assists: number(self.assists, "assists", of)?,
            multi_kill: multi_kill.transpose()?,
            mark: mark.ok_or_else(|| bad(&self.mark, "mark", of))?,
        })
    }
}

/// Keeps the games of a match, in order.
pub(crate) fn add(
    connection: &mut SqliteConnection,
    of: &MatchId,
    GameRecords::Moba(games): &GameRecords,
) -> Result<(), SaveError> {
    let Some(of_match) = row_of(connection, of)? else {
        return Err(diesel::result::Error::NotFound.into());
    };
    for (place, game) in (1..).zip(games) {
        let GameRecord {
            minutes,
            has_first_won,
            teams: (first, second),
            bad_call,
        } = game;
        let call = bad_call.as_ref();
        let row: i32 = diesel::insert_into(moba_games::table)
            .values((
                moba_games::of_match.eq(of_match),
                moba_games::number.eq::<i32>(place),
                moba_games::minutes.eq(whole(*minutes)),
                moba_games::first_won.eq(i32::from(*has_first_won)),
                moba_games::first_lead.eq(first.lead.map(|lead| whole(lead.gold))),
                moba_games::first_lead_minute.eq(first.lead.map(|lead| whole(lead.minute))),
                moba_games::second_lead.eq(second.lead.map(|lead| whole(lead.gold))),
                moba_games::second_lead_minute.eq(second.lead.map(|lead| whole(lead.minute))),
                moba_games::call_minute.eq(call.map(|call| whole(call.minute))),
                moba_games::call_attempt.eq(call.map(|call| attempt_text(call.attempt))),
                moba_games::call_gold.eq(call.map(|call| whole(call.gold))),
            ))
            .returning(moba_games::id)
            .get_result(connection)?;
        for (in_second, team) in [(0, first), (1, second)] {
            let players = (1..).zip(&team.players).map(|(place, one)| PlayerRow {
                game: row,
                in_second,
                place,
                player: one.player.to_string(),
                kills: whole(one.kills),
                deaths: whole(one.deaths),
                assists: whole(one.assists),
                multi_kill: one.multi_kill.map(whole),
                mark: mark_text(one.mark).to_owned(),
            });
            diesel::insert_into(moba_game_players::table)
                .values(players.collect::<Vec<_>>())
                .execute(connection)?;
        }
    }
    Ok(())
}

/// The games of a match, in order.
pub(crate) fn read(
    connection: &mut SqliteConnection,
    of: &MatchId,
) -> Result<GameRecords, SaveError> {
    let Some(of_match) = row_of(connection, of)? else {
        return Ok(GameRecords::Moba(Vec::new()));
    };
    let games: Vec<GameRow> = moba_games::table
        .filter(moba_games::of_match.eq(of_match))
        .order(moba_games::number)
        .select(GameRow::as_select())
        .load(connection)?;
    let players = players_of(connection, &games)?;
    let name = of.to_string();
    let games = games.iter().map(|game| game.read(&players, &name));
    Ok(GameRecords::Moba(games.collect::<Result<_, _>>()?))
}

/// The games of every match of a tournament that was played in a season.
pub(crate) fn of_season(
    connection: &mut SqliteConnection,
    tournament: &TournamentId,
    season: u16,
) -> Result<Vec<GameRecords>, SaveError> {
    let of = tournament.to_string();
    let played: Vec<i32> = matches::table
        .inner_join(stages::table.inner_join(splits::table))
        .filter(splits::tournament.eq(&of))
        .filter(matches::season.eq(i32::from(season)))
        .select(matches::id)
        .load(connection)?;
    let games: Vec<GameRow> = moba_games::table
        .filter(moba_games::of_match.eq_any(played))
        .order((moba_games::of_match, moba_games::number))
        .select(GameRow::as_select())
        .load(connection)?;
    let players = players_of(connection, &games)?;
    let of_game: BTreeMap<i32, &[PlayerRow]> = players
        .chunk_by(|one, next| one.game == next.game)
        .filter_map(|own| Some((own.first()?.game, own)))
        .collect();
    games
        .chunk_by(|one, next| one.of_match == next.of_match)
        .map(|games| {
            let games = games.iter().map(|game| {
                let players = of_game.get(&game.id).copied().unwrap_or_default();
                game.read(players, &of)
            });
            Ok(GameRecords::Moba(games.collect::<Result<_, _>>()?))
        })
        .collect()
}

/// Everyone who played in these games, game by game.
fn players_of(
    connection: &mut SqliteConnection,
    games: &[GameRow],
) -> Result<Vec<PlayerRow>, SaveError> {
    let ids = games.iter().map(|game| game.id);
    Ok(moba_game_players::table
        .filter(moba_game_players::game.eq_any(ids))
        .order((moba_game_players::game, moba_game_players::place))
        .select(PlayerRow::as_select())
        .load(connection)?)
}

/// The row of a match, if the save has it.
pub(crate) fn row_of(
    connection: &mut SqliteConnection,
    of: &MatchId,
) -> Result<Option<i32>, SaveError> {
    Ok(matches::table
        .inner_join(stages::table.inner_join(splits::table))
        .filter(splits::tournament.eq(of.tournament.to_string()))
        .filter(splits::key.eq(of.split.to_string()))
        .filter(stages::key.eq(of.stage.to_string()))
        .filter(matches::season.eq(i32::from(of.season)))
        .filter(matches::number.eq(i32::from(of.number)))
        .select(matches::id)
        .first(connection)
        .optional()?)
}

/// No number of a game is this high.
fn whole(number: u32) -> i32 {
    i32::try_from(number).unwrap_or(i32::MAX)
}

fn number(value: i32, what: &'static str, of: &str) -> Result<u32, SaveError> {
    u32::try_from(value).map_err(|_| bad(&value, what, of))
}

/// The table has both of these or none.
fn read_lead(
    (gold, minute): (Option<i32>, Option<i32>),
    of: &str,
) -> Result<Option<Lead>, SaveError> {
    let (Some(gold), Some(minute)) = (gold, minute) else {
        return Ok(None);
    };
    Ok(Some(Lead {
        gold: number(gold, "lead", of)?,
        minute: number(minute, "minute", of)?,
    }))
}

const fn attempt_text(attempt: Attempt) -> &'static str {
    match attempt {
        Attempt::Objective => "objective",
        Attempt::Fight => "fight",
        Attempt::Base => "base",
    }
}

const fn mark_text(mark: Mark) -> &'static str {
    match mark {
        Mark::Terrible => "terrible",
        Mark::Bad => "bad",
        Mark::Good => "good",
        Mark::Awesome => "awesome",
        Mark::Excellent => "excellent",
        Mark::Perfect => "perfect",
    }
}
