// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Each step of a career becomes a new file. So the save that the user loaded
//! stays as it was, and a step that fails changes nothing.

use std::fs::{self, File};
use std::io;
use std::path::PathBuf;

use app::{BrokenSave, NotMoved, NotSaved, Plan, PlayedMatch, SaveName, Step, Timeline};
use diesel::Connection;
use diesel::prelude::*;

use crate::career_rows::AUTOMATIC;
use crate::exchange::copy;
use crate::saves::{Open, career_of, file_name, files};
use crate::schema::{career, stamp};
use crate::{
    SaveError, SaveFile, Saves, Stamp, articles, feelings, games, talks, taunts, tournament_write,
};

/// How many automatic saves of a career remain.
const AUTOMATIC_SAVES: usize = 3;

impl Timeline for Saves {
    fn advance(&self, plan: Plan<'_>) -> Result<(), NotMoved> {
        let mut open = self.open();
        let Some(current) = open.as_mut().map_err(|broken| broken.clone())? else {
            return Ok(());
        };
        while let Some(step) = plan(&mut current.save)? {
            let before = current.save.summary().map_err(BrokenSave::from)?;
            let next = self
                .keep_step(current, &step)
                .map_err(|error| NotSaved::from(&error))?;
            // The game keeps one save for each day, as it was last.
            let is_same_day = before.name == SaveName::Automatic && before.today == step.today;
            let replaced = is_same_day.then(|| current.file.clone());
            // Windows doesn't delete a file that is open, and this closes the old one.
            *current = next;
            self.delete_old(before.career, replaced);
        }
        Ok(())
    }
}

impl Saves {
    /// Writes the next save beside the current one, and opens it.
    fn keep_step(&self, current: &mut Open, step: &Step) -> Result<Open, SaveError> {
        let not_created = |source| SaveError::NotCreated {
            file: self.folder.clone(),
            source,
        };
        let before = current.save.stamp()?;
        let now = (self.stamp)().map_err(not_created)?;
        let newest = files(&self.folder)?
            .iter()
            .filter_map(|file| career_of(file))
            .filter(|(career, _)| *career == before.career)
            .map(|(_, made)| made)
            .fold(before.made, i64::max);
        let stamp = Stamp {
            // Two steps can take less than a millisecond, and a clock can go
            // back. The newest save must still be the one that goes on.
            made: now.made.max(newest.saturating_add(1)),
            ..before
        };
        let draft = File::open(&current.file)
            .and_then(|mut source| copy(&mut source, &self.folder))
            .map_err(not_created)?;
        SaveFile::open(&draft)?.take(step, stamp)?;
        let file = self.folder.join(file_name(stamp, 1));
        draft
            .persist_noclobber(&file)
            .map_err(|error| not_created(error.error))?;
        let save = SaveFile::open(&file)?;
        Ok(Open { file, save })
    }

    /// Deletes the automatic saves of a career that aren't among the newest. One
    /// that the system keeps is no reason to stop, because the next step tries
    /// again.
    fn delete_old(&self, career: u64, replaced: Option<PathBuf>) {
        let mut automatic: Vec<(i64, PathBuf)> = files(&self.folder)
            .unwrap_or_default()
            .into_iter()
            .filter(|file| career_of(file).is_some_and(|(of, _)| of == career))
            .filter(|file| Some(file) != replaced.as_ref())
            .filter_map(|file| {
                let summary = SaveFile::open(&file).ok()?.summary().ok()?;
                let is_automatic = summary.name == SaveName::Automatic;
                is_automatic.then_some((summary.made, file))
            })
            .collect();
        automatic.sort();
        let old = automatic.len().saturating_sub(AUTOMATIC_SAVES);
        let old = automatic.into_iter().take(old).map(|(_, file)| file);
        for file in replaced.into_iter().chain(old) {
            let _: io::Result<()> = fs::remove_file(file);
        }
    }
}

impl SaveFile {
    fn take(&mut self, step: &Step, now: Stamp) -> Result<(), SaveError> {
        let Step {
            today,
            new_season,
            new_matches,
            results,
            morale,
            trust,
            asked,
            endings,
            held,
            response,
            articles,
        } = step;
        self.connection.transaction(|connection| {
            if let Some(season) = new_season {
                tournament_write::season(connection, season)?;
            }
            for one in new_matches {
                tournament_write::due(connection, one)?;
            }
            for PlayedMatch { id, score, games } in results {
                tournament_write::result(connection, id, *score)?;
                games::add(connection, id, games)?;
            }
            feelings::change(connection, morale, trust)?;
            for (number, ending) in endings {
                talks::end(connection, *number, *ending)?;
            }
            if let Some(talk) = asked {
                talks::add(connection, talk)?;
            }
            if let Some(held) = held {
                talks::held(connection, held)?;
            }
            if let Some((article, response)) = response {
                taunts::respond(connection, *article, *response)?;
            }
            for article in articles {
                articles::add(connection, article)?;
            }
            diesel::update(career::table)
                .set(career::today.eq(today.to_string()))
                .execute(connection)?;
            diesel::update(stamp::table)
                .set((
                    stamp::made.eq(now.made),
                    stamp::kind.eq(AUTOMATIC),
                    stamp::name.eq(None::<String>),
                ))
                .execute(connection)?;
            Ok(())
        })
    }
}
