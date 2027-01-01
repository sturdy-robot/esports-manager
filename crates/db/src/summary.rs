// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the list of saves shows, and the name that the user gives one.

use app::SaveSummary;
use diesel::prelude::*;
use domain::Name;

use crate::career_rows::{CoachRow, NAMED, StampRow};
use crate::read::{now, team};
use crate::rows::PackageRow;
use crate::schema::{coach, packages, stamp};
use crate::{SaveError, SaveFile};

impl SaveFile {
    /// What the list of saves shows. It reads no players.
    pub(crate) fn summary(&mut self) -> Result<SaveSummary, SaveError> {
        let connection = &mut self.connection;
        let row: StampRow = stamp::table
            .select(StampRow::as_select())
            .first(connection)?;
        let coach: CoachRow = coach::table
            .select(CoachRow::as_select())
            .first(connection)?;
        let world: Vec<PackageRow> = packages::table
            .order(packages::place)
            .select(PackageRow::as_select())
            .load(connection)?;
        let now = now(connection)?;
        let (team, logo) = team(connection, &now.team)?;
        let of = row.read();
        Ok(SaveSummary {
            career: of.career,
            made: of.made,
            name: row.save_name()?,
            world: world
                .iter()
                .map(PackageRow::read)
                .collect::<Result<_, _>>()?,
            coach: coach.read()?.name,
            team_id: now.team,
            team,
            logo,
            today: now.today,
        })
    }

    pub(crate) fn rename(&mut self, name: &Name) -> Result<(), SaveError> {
        diesel::update(stamp::table)
            .set((stamp::kind.eq(NAMED), stamp::name.eq(name.to_string())))
            .execute(&mut self.connection)?;
        Ok(())
    }
}
