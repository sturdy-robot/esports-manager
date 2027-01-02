// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reads and validates content packages written in RON (ADR 0003).

mod checked;
mod convert;
mod files;
mod links;
mod load;
mod news;
mod parse;
mod picture;
mod piece;
mod raw;
mod reader;
mod tournament;

pub use load::Folders;
