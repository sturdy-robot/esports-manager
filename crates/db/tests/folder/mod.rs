// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A folder of saves, as the game and other programs use it.

use std::path::Path;

use app::BrokenSave;
use db::Saves;
use diesel::connection::SimpleConnection;
use diesel::{Connection, SqliteConnection};

pub(crate) fn resume(folder: &Path) -> Saves {
    Saves::resume(folder.to_owned(), || Err(std::io::Error::other("no time")))
}

pub(crate) fn in_progress(saves: &Saves) -> Result<Option<u64>, BrokenSave> {
    saves.ask(|save| Ok(save.stamp()?.career))
}

/// Changes a closed save the way another program would.
pub(crate) fn tamper(file: &Path, sql: &str) {
    let mut connection = SqliteConnection::establish(file.to_str().unwrap()).unwrap();
    connection
        .batch_execute(&format!("PRAGMA foreign_keys = OFF; {sql}"))
        .unwrap();
}
