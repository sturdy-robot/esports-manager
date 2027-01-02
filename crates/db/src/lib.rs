// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Stores each save in one `SQLite` file (ADR 0004).

mod article_rows;
mod articles;
mod bracket_rows;
mod career_rows;
mod error;
mod exchange;
mod feelings;
mod file;
mod games;
mod genders;
mod moba_rows;
mod news;
mod news_rows;
mod picture_rows;
mod quotes;
mod read;
mod rows;
mod saves;
mod schema;
mod source_rows;
mod summary;
mod talks;
mod taunts;
mod timeline;
mod tournament_read;
mod tournament_rows;
mod tournament_write;
mod write;

pub use error::SaveError;
pub use file::{Beginning, SaveFile, Stamp};
pub use saves::Saves;
