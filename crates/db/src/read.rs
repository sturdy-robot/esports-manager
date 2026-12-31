// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use app::{BrokenSave, GenreContent, Now, Save, Svg};
use diesel::prelude::*;
use domain::{Language, LanguageLevel, PlayerId, Team, TeamId};
use moba::{Player, Role, RoleId};

use crate::moba_rows::{MobaPlayerRow, RoleRow};
use crate::rows::{CareerRow, LanguageRow, PlayerRow, TeamRow};
use crate::schema::{career, moba_players, moba_roles, player_languages, players, teams};
use crate::{SaveError, SaveFile};

impl Save for SaveFile {
    fn now(&mut self) -> Result<Now, BrokenSave> {
        Ok(now(&mut self.connection)?)
    }

    fn team(&mut self, id: &TeamId) -> Result<(Team, Option<Svg>), BrokenSave> {
        Ok(team(&mut self.connection, id)?)
    }

    fn players_of(&mut self, team: &TeamId) -> Result<GenreContent, BrokenSave> {
        Ok(GenreContent::Moba(moba::Content {
            roles: roles(&mut self.connection)?,
            players: players_of(&mut self.connection, team)?,
        }))
    }
}

fn now(connection: &mut SqliteConnection) -> Result<Now, SaveError> {
    career::table
        .select(CareerRow::as_select())
        .first(connection)?
        .read()
}

fn team(connection: &mut SqliteConnection, id: &TeamId) -> Result<(Team, Option<Svg>), SaveError> {
    teams::table
        .find(id.to_string())
        .select(TeamRow::as_select())
        .first(connection)?
        .read()
}

fn roles(connection: &mut SqliteConnection) -> Result<BTreeMap<RoleId, Role>, SaveError> {
    let rows = moba_roles::table
        .select(RoleRow::as_select())
        .load(connection)?;
    rows.iter().map(RoleRow::read).collect()
}

fn players_of(
    connection: &mut SqliteConnection,
    team: &TeamId,
) -> Result<BTreeMap<PlayerId, Player>, SaveError> {
    let team = team.to_string();
    let mut languages = languages_of(connection, &team)?;
    let rows: Vec<(PlayerRow, MobaPlayerRow)> = players::table
        .inner_join(moba_players::table)
        .filter(players::team.eq(team))
        .select((PlayerRow::as_select(), MobaPlayerRow::as_select()))
        .load(connection)?;
    rows.iter()
        .map(|(row, moba)| {
            let spoken = languages.remove(&row.id).unwrap_or_default();
            let (id, person, team) = row.read(spoken)?;
            let (role, skills) = moba.read()?;
            let player = Player {
                person,
                team,
                role,
                skills,
            };
            Ok((id, player))
        })
        .collect()
}

/// What each player of a team speaks, by the player's id.
fn languages_of(
    connection: &mut SqliteConnection,
    team: &str,
) -> Result<BTreeMap<String, BTreeMap<Language, LanguageLevel>>, SaveError> {
    let rows: Vec<LanguageRow> = player_languages::table
        .inner_join(players::table)
        .filter(players::team.eq(team))
        .select(LanguageRow::as_select())
        .load(connection)?;
    let mut languages: BTreeMap<_, BTreeMap<_, _>> = BTreeMap::new();
    for row in &rows {
        let (language, level) = row.read()?;
        let spoken = languages.entry(row.player.clone()).or_default();
        spoken.insert(language, level);
    }
    Ok(languages)
}
