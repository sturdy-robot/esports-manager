// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Stores each save in one `SQLite` file (ADR 0004).

mod error;
mod file;
mod moba_rows;
mod read;
mod rows;
mod schema;
mod write;

pub use error::SaveError;
pub use file::SaveFile;
