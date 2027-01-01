// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A folder of saves, as the game uses it.

use std::path::Path;

use app::BrokenSave;
use db::Saves;

pub(crate) fn resume(folder: &Path) -> Saves {
    Saves::resume(folder.to_owned(), || Err(std::io::Error::other("no time")))
}

pub(crate) fn in_progress(saves: &Saves) -> Result<Option<u64>, BrokenSave> {
    saves.ask(|save| Ok(save.stamp()?.career))
}
