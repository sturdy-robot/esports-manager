// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where teams come from. The rows follow the rules of `rows`.

use diesel::prelude::*;
use diesel::sqlite::Sqlite;
use domain::{Origin, Places, SplitPart, TournamentId};

use crate::SaveError;
use crate::rows::{bad, id};
use crate::schema::{next_season_sources, stage_sources};
use crate::tournament_rows::{count, key, number};

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = stage_sources, check_for_backend(Sqlite))]
pub(crate) struct SourceRow {
    stage: i32,
    place: i32,
    source_tournament: Option<String>,
    source_split: Option<String>,
    source_stage: Option<String>,
    best: i32,
    worst: i32,
}

impl SourceRow {
    pub(crate) fn new(stage: i32, place: i32, places: &Places) -> Self {
        let Places { of, from, to } = places;
        let (source_tournament, source_split, source_stage) = match of {
            Origin::Stage(stage) => (None, None, Some(stage.to_string())),
            Origin::Split(part) => {
                let (tournament, split, stage) = texts(part);
                (Some(tournament), Some(split), stage)
            }
        };
        Self {
            stage,
            place,
            source_tournament,
            source_split,
            source_stage,
            best: number(*from),
            worst: number(*to),
        }
    }

    pub(crate) fn read(&self, of: &str) -> Result<Places, SaveError> {
        let stage = self.source_stage.as_deref();
        let source = match (&self.source_tournament, &self.source_split, stage) {
            (Some(tournament), Some(split), stage) => part((tournament, split, stage), of)?.into(),
            (None, None, Some(stage)) => Origin::Stage(key(stage, of)?),
            // The table refuses these.
            (Some(_), None, _) | (None, Some(_), _) | (None, None, None) => {
                return Err(bad("nothing", "source of teams", of));
            }
        };
        Ok(Places {
            of: source,
            from: count(self.best, "best place", of)?,
            to: count(self.worst, "worst place", of)?,
        })
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = next_season_sources, check_for_backend(Sqlite))]
pub(crate) struct NextSeasonRow {
    tournament: String,
    place: i32,
    source_tournament: String,
    source_split: String,
    source_stage: Option<String>,
    best: i32,
    worst: i32,
}

impl NextSeasonRow {
    pub(crate) fn new(tournament: &TournamentId, place: i32, places: &Places<SplitPart>) -> Self {
        let Places { of, from, to } = places;
        let (source_tournament, source_split, source_stage) = texts(of);
        Self {
            tournament: tournament.to_string(),
            place,
            source_tournament,
            source_split,
            source_stage,
            best: number(*from),
            worst: number(*to),
        }
    }

    pub(crate) fn read(&self) -> Result<Places<SplitPart>, SaveError> {
        let of = &self.tournament;
        let stage = self.source_stage.as_deref();
        Ok(Places {
            of: part((&self.source_tournament, &self.source_split, stage), of)?,
            from: count(self.best, "best place", of)?,
            to: count(self.worst, "worst place", of)?,
        })
    }
}

fn texts(part: &SplitPart) -> (String, String, Option<String>) {
    let SplitPart {
        tournament,
        split,
        stage,
    } = part;
    let stage = stage.as_ref().map(ToString::to_string);
    (tournament.to_string(), split.to_string(), stage)
}

fn part(
    (tournament, split, stage): (&str, &str, Option<&str>),
    of: &str,
) -> Result<SplitPart, SaveError> {
    Ok(SplitPart {
        tournament: id(tournament, "tournament", of)?,
        split: key(split, of)?,
        stage: stage.map(|stage| key(stage, of)).transpose()?,
    })
}
