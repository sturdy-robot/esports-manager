// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::path::Path;

use app::{CoachPicture, Now, World};
use diesel::connection::SimpleConnection;
use diesel::migration::{Migration, MigrationSource};
use diesel::sql_types::Integer;
use diesel::sqlite::Sqlite;
use diesel::{Connection, ConnectionError, RunQueryDsl, SqliteConnection, dsl, select};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};
use domain::Coach;

use crate::{SaveError, write};

const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

/// Tells a save from any other `SQLite` file. It spells "eSM" and a 1.
const APPLICATION: i32 = 0x6553_4d31;

/// An open save. It implements [`app::Save`].
pub struct SaveFile {
    pub(crate) connection: SqliteConnection,
}

/// Which save this is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    /// Every save of a career has the same number, and no other career has it.
    pub career: u64,
    /// Decides everything random in the career (ADR 0005).
    pub seed: u64,
    /// When the user made it, in milliseconds since 1970.
    pub made: i64,
}

/// How a career begins.
#[derive(Debug, Clone, Copy)]
pub struct Beginning<'a> {
    /// Which save this is.
    pub stamp: Stamp,
    /// The person that the user plays.
    pub coach: &'a Coach,
    /// That person's face.
    pub picture: &'a CoachPicture,
    /// The day and the team.
    pub now: &'a Now,
}

impl SaveFile {
    /// Makes a save that starts from this world, and opens it. It copies the
    /// world, so a later change to a package doesn't alter the save (ADR 0003).
    ///
    /// # Errors
    ///
    /// Returns an error if the file exists or can't be written. It never leaves
    /// half a save behind.
    pub fn create(file: &Path, world: &World, beginning: Beginning<'_>) -> Result<Self, SaveError> {
        let not_created = |source| SaveError::NotCreated {
            file: file.to_owned(),
            source,
        };
        let folder = file.parent().unwrap_or(Path::new("."));
        // Only a whole save gets the real name.
        let draft = tempfile::NamedTempFile::new_in(folder)
            .map_err(not_created)?
            .into_temp_path();
        let mut save = Self::connect(&draft)?;
        save.fill(world, beginning)?;
        drop(save);
        draft
            .persist_noclobber(file)
            .map_err(|error| not_created(error.error))?;
        Self::open(file)
    }

    /// Opens a save.
    ///
    /// # Errors
    ///
    /// Returns an error if the file isn't there, isn't a save, or comes from
    /// another version of the game.
    pub fn open(file: &Path) -> Result<Self, SaveError> {
        // `SQLite` would make an empty file.
        fs::File::open(file).map_err(|source| SaveError::NotFound {
            file: file.to_owned(),
            source,
        })?;
        let mut save = Self::connect(file)?;
        if save.application().ok() != Some(APPLICATION) {
            return Err(SaveError::NotASave {
                file: file.to_owned(),
            });
        }
        if save.has_our_tables()? {
            Ok(save)
        } else {
            Err(SaveError::OtherVersion {
                file: file.to_owned(),
            })
        }
    }

    fn connect(file: &Path) -> Result<Self, SaveError> {
        let not_opened = |source| SaveError::NotOpened {
            file: file.to_owned(),
            source,
        };
        let not_unicode = || ConnectionError::BadConnection("the path isn't Unicode".to_owned());
        let address = file.to_str().ok_or_else(not_unicode).map_err(not_opened)?;
        let mut connection = SqliteConnection::establish(address).map_err(not_opened)?;
        // `SQLite` ignores references unless each connection asks for them.
        connection.batch_execute("PRAGMA foreign_keys = ON")?;
        Ok(Self { connection })
    }

    fn fill(&mut self, world: &World, beginning: Beginning<'_>) -> Result<(), SaveError> {
        self.connection
            .batch_execute(&format!("PRAGMA application_id = {APPLICATION}"))?;
        self.connection
            .run_pending_migrations(MIGRATIONS)
            .map_err(SaveError::NoTables)?;
        self.connection
            .transaction(|connection| write::world(connection, world, beginning))
    }

    fn application(&mut self) -> Result<i32, diesel::result::Error> {
        let id = dsl::sql::<Integer>("(SELECT application_id FROM pragma_application_id)");
        select(id).get_result(&mut self.connection)
    }

    /// Whether the save has run exactly the migrations of this version.
    // The second migration must also copy an older save and update it (ADR 0004).
    fn has_our_tables(&mut self) -> Result<bool, SaveError> {
        let ours =
            MigrationSource::<Sqlite>::migrations(&MIGRATIONS).map_err(SaveError::NoTables)?;
        let mut ours: Vec<_> = ours
            .iter()
            .map(|migration| migration.name().version().as_owned())
            .collect();
        let mut theirs = self
            .connection
            .applied_migrations()
            .map_err(SaveError::NoTables)?;
        ours.sort();
        theirs.sort();
        Ok(ours == theirs)
    }
}
