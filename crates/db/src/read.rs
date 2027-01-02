// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};

use app::{
    BrokenSave, CoachPicture, DueMatch, FIRST_SEASON, GameRecords, GenreContent, Image, KeptMatch,
    KeptTalk, KeptTaunt, KeptTournament, MatchId, NewsChoices, Now, Save, Svg,
};
use diesel::prelude::*;
use domain::{
    Background, Coach, Date, Effect, Key, Language, LanguageLevel, Match, Morale, Person,
    Personality, PlayerId, Score, Team, TeamId, TournamentId, Trust,
};
use moba::{Player, Role, RoleId};

use crate::career_rows::{BackgroundRow, CareerRow, CoachRow, EffectRow, StampRow};
use crate::genders;
use crate::moba_rows::{MobaPlayerRow, RoleRow};
use crate::picture_rows::{CoachPictureRow, PictureRow};
use crate::rows::{LanguageRow, PlayerRow, TeamRow};
use crate::schema::{
    background_effects, backgrounds, career, coach, coach_picture, moba_players, moba_roles,
    player_languages, player_pictures, players, stamp, teams,
};
use crate::{
    SaveError, SaveFile, Stamp, feelings, games, news, player_read, talks, taunts, tournament_read,
};

impl Save for SaveFile {
    fn now(&mut self) -> Result<Now, BrokenSave> {
        Ok(now(&mut self.connection)?)
    }

    fn seed(&mut self) -> Result<u64, BrokenSave> {
        Ok(self.stamp()?.seed)
    }

    fn effects(&mut self) -> Result<BTreeSet<Effect>, BrokenSave> {
        let (_, background) = self.coach()?;
        Ok(background.effects)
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

    fn find_player(&mut self, id: &PlayerId) -> Result<Option<GenreContent>, BrokenSave> {
        let Some(player) = player_read::player(&mut self.connection, id)? else {
            return Ok(None);
        };
        Ok(Some(GenreContent::Moba(moba::Content {
            roles: roles(&mut self.connection)?,
            players: [(id.clone(), player)].into(),
        })))
    }

    fn matches_of(&mut self, id: &PlayerId) -> Result<Vec<(MatchId, Match, Score)>, BrokenSave> {
        Ok(player_read::matches_of(&mut self.connection, id)?)
    }

    fn pictures_of(&mut self, team: &TeamId) -> Result<BTreeMap<PlayerId, Image>, BrokenSave> {
        Ok(pictures_of(&mut self.connection, team)?)
    }

    fn morale(&mut self) -> Result<BTreeMap<PlayerId, Morale>, BrokenSave> {
        Ok(feelings::morale(&mut self.connection)?)
    }

    fn trust(&mut self) -> Result<BTreeMap<PlayerId, Trust>, BrokenSave> {
        Ok(feelings::trust(&mut self.connection)?)
    }

    fn personality(&mut self, player: &PlayerId) -> Result<Personality, BrokenSave> {
        Ok(feelings::personality(&mut self.connection, player)?)
    }

    fn talks(&mut self) -> Result<Vec<KeptTalk>, BrokenSave> {
        Ok(talks::read(&mut self.connection)?)
    }

    fn last_results(&mut self, team: &TeamId, most: u8) -> Result<Vec<(Match, Score)>, BrokenSave> {
        Ok(tournament_read::last_results(
            &mut self.connection,
            team,
            most,
        )?)
    }

    fn games(&mut self, id: &MatchId) -> Result<GameRecords, BrokenSave> {
        Ok(games::read(&mut self.connection, id)?)
    }

    fn season_games(
        &mut self,
        tournament: &TournamentId,
        season: u16,
    ) -> Result<Vec<GameRecords>, BrokenSave> {
        Ok(games::of_season(&mut self.connection, tournament, season)?)
    }

    fn tournaments(&mut self) -> Result<BTreeMap<TournamentId, KeptTournament>, BrokenSave> {
        Ok(tournament_read::tournaments(&mut self.connection)?)
    }

    fn tournament(&mut self, id: &TournamentId) -> Result<Option<KeptTournament>, BrokenSave> {
        Ok(tournament_read::tournament(&mut self.connection, id)?)
    }

    fn matches(
        &mut self,
        tournament: &TournamentId,
        split: &Key,
    ) -> Result<Vec<KeptMatch>, BrokenSave> {
        // No career has a second season yet.
        let season = FIRST_SEASON;
        Ok(tournament_read::matches(
            &mut self.connection,
            tournament,
            split,
            season,
        )?)
    }

    fn due_on(&mut self, day: Date) -> Result<Vec<DueMatch>, BrokenSave> {
        Ok(tournament_read::due_on(&mut self.connection, day)?)
    }

    fn next_match_day(&mut self, team: &TeamId) -> Result<Option<Date>, BrokenSave> {
        Ok(tournament_read::next_match_day(&mut self.connection, team)?)
    }

    fn taunts(&mut self, since: Date) -> Result<Vec<KeptTaunt>, BrokenSave> {
        Ok(taunts::since(&mut self.connection, since)?)
    }

    fn news_choices(&mut self) -> Result<NewsChoices, BrokenSave> {
        Ok(news::choices(&mut self.connection)?)
    }
}

impl SaveFile {
    /// Which save this is.
    ///
    /// # Errors
    ///
    /// Returns an error if the save is damaged.
    pub fn stamp(&mut self) -> Result<Stamp, SaveError> {
        let row: StampRow = stamp::table
            .select(StampRow::as_select())
            .first(&mut self.connection)?;
        Ok(row.read())
    }

    /// The person that the user plays, and what they did before.
    ///
    /// # Errors
    ///
    /// Returns an error if the save is damaged.
    pub fn coach(&mut self) -> Result<(Coach, Background), SaveError> {
        let (coach, background): (CoachRow, BackgroundRow) = coach::table
            .inner_join(backgrounds::table)
            .select((CoachRow::as_select(), BackgroundRow::as_select()))
            .first(&mut self.connection)?;
        let coach = coach.read()?;
        let effects = background_effects::table
            .filter(background_effects::background.eq(coach.background.to_string()))
            .select(EffectRow::as_select())
            .load(&mut self.connection)?;
        let effects = effects
            .iter()
            .map(EffectRow::read)
            .collect::<Result<_, _>>()?;
        Ok((coach, background.read(effects)?))
    }

    /// The face of the person that the user plays.
    ///
    /// # Errors
    ///
    /// Returns an error if the save is damaged.
    pub fn coach_picture(&mut self) -> Result<CoachPicture, SaveError> {
        let row: CoachPictureRow = coach_picture::table
            .select(CoachPictureRow::as_select())
            .first(&mut self.connection)?;
        row.read()
    }
}

pub(crate) fn now(connection: &mut SqliteConnection) -> Result<Now, SaveError> {
    career::table
        .select(CareerRow::as_select())
        .first(connection)?
        .read()
}

pub(crate) fn team(
    connection: &mut SqliteConnection,
    id: &TeamId,
) -> Result<(Team, Option<Svg>), SaveError> {
    let id = id.to_string();
    let genders = genders::read(connection, &id)?;
    teams::table
        .find(&id)
        .select(TeamRow::as_select())
        .first(connection)?
        .read(genders)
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
            player_of(row, moba, spoken)
        })
        .collect()
}

pub(crate) fn player_of(
    row: &PlayerRow,
    moba: &MobaPlayerRow,
    spoken: BTreeMap<Language, LanguageLevel>,
) -> Result<(PlayerId, Player), SaveError> {
    let (id, person, team) = row.read(spoken)?;
    let (role, skills) = moba.read()?;
    let player = Player {
        person,
        team,
        role,
        skills,
    };
    Ok((id, player))
}

fn pictures_of(
    connection: &mut SqliteConnection,
    team: &TeamId,
) -> Result<BTreeMap<PlayerId, Image>, SaveError> {
    let rows: Vec<PictureRow> = player_pictures::table
        .inner_join(players::table)
        .filter(players::team.eq(team.to_string()))
        .select(PictureRow::as_select())
        .load(connection)?;
    rows.into_iter().map(PictureRow::read).collect()
}

/// Who a player is.
pub(crate) fn person(
    connection: &mut SqliteConnection,
    id: &PlayerId,
) -> Result<Person, SaveError> {
    let row: PlayerRow = players::table
        .find(id.to_string())
        .select(PlayerRow::as_select())
        .first(connection)?;
    let languages: Vec<LanguageRow> = player_languages::table
        .filter(player_languages::player.eq(&row.id))
        .select(LanguageRow::as_select())
        .load(connection)?;
    let languages = languages.iter().map(LanguageRow::read);
    let (_, person, _) = row.read(languages.collect::<Result<_, _>>()?)?;
    Ok(person)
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
