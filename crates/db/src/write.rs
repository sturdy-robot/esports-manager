// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use app::{GenreContent, World};
use diesel::{ExpressionMethods, RunQueryDsl, SqliteConnection, insert_into};
use domain::{Morale, PlayerId, Seasons, Trust};
use moba::Player;

use crate::career_rows::{BackgroundRow, CareerRow, CoachRow, EffectRow, StampRow};
use crate::feelings::{self, points};
use crate::genders;
use crate::moba_rows::{MobaPlayerRow, RoleRow};
use crate::picture_rows::{CoachPictureRow, PictureRow};
use crate::rows::{LanguageRow, PackageRow, PlayerRow, RegionRow, TeamRow};
use crate::schema::{
    background_effects, backgrounds, career, coach, coach_picture, moba_players, moba_roles,
    packages, player_languages, player_pictures, players, regions, stamp, teams,
};
use crate::tournament_write::{due, tournament};
use crate::{Beginning, SaveError, news};

/// Fills an empty save. What points at something comes after it.
pub(crate) fn world(
    connection: &mut SqliteConnection,
    world: &World,
    beginning: Beginning<'_>,
) -> Result<(), SaveError> {
    let World {
        packages,
        start,
        backgrounds,
        regions,
        teams,
        logos,
        tournaments,
        tournament_logos,
        pictures,
        // The career has its own, for every player.
        personalities: _,
        news: made_of,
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
        genders::write(connection, &id.to_string(), &team.genders)?;
    }
    for (id, one) in tournaments {
        tournament(connection, id, one, tournament_logos.get(id))?;
    }
    for (id, background) in backgrounds {
        let row = BackgroundRow::new(id, background);
        insert_into(backgrounds::table)
            .values(row)
            .execute(connection)?;
        for effect in &background.effects {
            insert_into(background_effects::table)
                .values(EffectRow::new(id, *effect))
                .execute(connection)?;
        }
    }
    career(connection, Seasons::new(start.season()), beginning)?;
    moba(connection, content)?;
    for (id, listener) in beginning.characters {
        feelings::begin(connection, id, *listener)?;
    }
    for (id, picture) in pictures {
        insert_into(player_pictures::table)
            .values(PictureRow::new(id, picture))
            .execute(connection)?;
    }
    news::begin(connection, made_of)
}

fn career(
    connection: &mut SqliteConnection,
    seasons: Seasons,
    beginning: Beginning<'_>,
) -> Result<(), SaveError> {
    let Beginning {
        stamp,
        coach,
        picture,
        now,
        draws,
        // They come after the players.
        characters: _,
    } = beginning;
    insert_into(stamp::table)
        .values(StampRow::first_day(stamp))
        .execute(connection)?;
    insert_into(coach::table)
        .values(CoachRow::new(coach))
        .execute(connection)?;
    insert_into(coach_picture::table)
        .values(CoachPictureRow::new(picture))
        .execute(connection)?;
    insert_into(career::table)
        .values(CareerRow::new(seasons, now))
        .execute(connection)?;
    for one in draws {
        due(connection, one)?;
    }
    Ok(())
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
        .values((
            &row,
            players::morale.eq(points(Morale::OKAY)),
            players::trust.eq(points(Trust::START)),
        ))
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
