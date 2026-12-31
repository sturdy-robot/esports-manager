// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use app::{GenreContent, Now, World};
use diesel::{RunQueryDsl, SqliteConnection, insert_into};
use domain::PlayerId;
use moba::Player;

use crate::SaveError;
use crate::moba_rows::{MobaPlayerRow, RoleRow};
use crate::rows::{CareerRow, LanguageRow, PackageRow, PlayerRow, RegionRow, TeamRow};
use crate::schema::{
    career, moba_players, moba_roles, packages, player_languages, players, regions, teams,
};

/// Fills an empty save. What points at something comes after it.
pub(crate) fn world(
    connection: &mut SqliteConnection,
    world: &World,
    now: &Now,
) -> Result<(), SaveError> {
    let World {
        packages,
        // New Game uses these two before the save exists.
        start: _,
        backgrounds: _,
        regions,
        teams,
        logos,
        genre: GenreContent::Moba(content),
    } = world;
    for (place, package) in (1..).zip(packages) {
        let row = PackageRow::new(place, package);
        insert_into(packages::table)
            .values(row)
            .execute(connection)?;
    }
    for (id, region) in regions {
        let row = RegionRow::new(id, region);
        insert_into(regions::table)
            .values(row)
            .execute(connection)?;
    }
    for (id, team) in teams {
        let row = TeamRow::new(id, team, logos.get(id));
        insert_into(teams::table).values(row).execute(connection)?;
    }
    insert_into(career::table)
        .values(CareerRow::new(now))
        .execute(connection)?;
    moba(connection, content)
}

fn moba(connection: &mut SqliteConnection, content: &moba::Content) -> Result<(), SaveError> {
    let moba::Content { roles, players } = content;
    for (id, role) in roles {
        let row = RoleRow::new(id, role);
        insert_into(moba_roles::table)
            .values(row)
            .execute(connection)?;
    }
    for (id, one) in players {
        player(connection, id, one)?;
    }
    Ok(())
}

fn player(
    connection: &mut SqliteConnection,
    id: &PlayerId,
    player: &Player,
) -> Result<(), SaveError> {
    let Player {
        person,
        team,
        role,
        skills,
    } = player;
    let row = PlayerRow::new(id, person, team.as_ref());
    insert_into(players::table)
        .values(&row)
        .execute(connection)?;
    let languages: Vec<LanguageRow> = person
        .languages
        .iter()
        .map(|(language, level)| LanguageRow::new(&row.id, language, *level))
        .collect();
    insert_into(player_languages::table)
        .values(languages)
        .execute(connection)?;
    insert_into(moba_players::table)
        .values(MobaPlayerRow::new(&row.id, role, skills))
        .execute(connection)?;
    Ok(())
}
