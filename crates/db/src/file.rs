// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind, Read};
use std::path::Path;

use app::{CoachPicture, DueMatch, Now, World};
use diesel::connection::SimpleConnection;
use diesel::migration::{Migration, MigrationSource};
use diesel::sql_types::Integer;
use diesel::sqlite::Sqlite;
use diesel::{Connection, ConnectionError, RunQueryDsl, SqliteConnection, dsl, select};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};
use domain::{Coach, Listener, PlayerId};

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
    /// The matches of the first season that are known.
    pub draws: &'a [DueMatch],
    /// What each player is like, and how much they trust the coach.
    pub characters: &'a BTreeMap<PlayerId, Listener>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SaveVersion {
    Ours,
    Newer,
    Other,
}

/// What every `SQLite` file begins with.
const SQLITE: &[u8; 16] = b"SQLite format 3\0";
/// The program's own number comes after this many more bytes.
const BEFORE_APPLICATION: usize = 52;

/// Whether the file says that it is a save, without opening it in `SQLite`,
/// which could write next to it.
pub(crate) fn has_our_mark(file: &mut impl Read) -> io::Result<bool> {
    let mut start = [0; SQLITE.len() + BEFORE_APPLICATION + size_of::<i32>()];
    match file.read_exact(&mut start) {
        Err(error) if error.kind() == ErrorKind::UnexpectedEof => return Ok(false),
        read => read?,
    }
    Ok(start.starts_with(SQLITE) && start.ends_with(&APPLICATION.to_be_bytes()))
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
        match save.version()? {
            SaveVersion::Ours => Ok(save),
            version @ (SaveVersion::Newer | SaveVersion::Other) => Err(SaveError::OtherVersion {
                file: file.to_owned(),
                is_newer: version == SaveVersion::Newer,
            }),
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

    /// Compares the migrations that the save has run with the ones we have.
    // The second migration must also copy an older save and update it (ADR 0004).
    fn version(&mut self) -> Result<SaveVersion, SaveError> {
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
        Ok(if ours == theirs {
            SaveVersion::Ours
        } else if theirs.starts_with(&ours) {
            SaveVersion::Newer
        } else {
            SaveVersion::Other
        })
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Error, Read, Result};

    use super::{APPLICATION, has_our_mark};

    fn start(text: &[u8; 16], application: i32) -> Vec<u8> {
        [&text[..], &[7; 52], &application.to_be_bytes(), b"the rest"].concat()
    }

    #[test]
    fn only_a_save_has_our_mark() {
        let sqlite = b"SQLite format 3\0";
        for (file, is_ours) in [
            (start(sqlite, APPLICATION), true),
            (start(sqlite, 0), false),
            (start(b"Another program.", APPLICATION), false),
            (sqlite.to_vec(), false),
        ] {
            assert_eq!(has_our_mark(&mut file.as_slice()).unwrap(), is_ours);
        }
    }

    /// Such as a stick that the user pulled out.
    #[test]
    fn a_file_that_cant_be_read_is_not_another_programs() {
        struct Gone;
        impl Read for Gone {
            fn read(&mut self, _: &mut [u8]) -> Result<usize> {
                Err(Error::other("gone"))
            }
        }
        assert!(has_our_mark(&mut Gone).is_err());
    }
}
