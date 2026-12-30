// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Plays and scripts the game without a window (ADR 0001).

mod texts;

use clap::{Parser, Subcommand};

use texts::Texts;
pub use texts::{Language, TextError};

/// What the user typed.
#[derive(Debug, Parser)]
#[command(name = "esm")]
pub struct Arguments {
    /// The language of the output.
    #[arg(long, value_enum, default_value_t = Language::En)]
    pub lang: Language,
    /// What to do.
    #[command(subcommand)]
    pub command: Command,
}

/// What the CLI can do.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Show the version of the game.
    About,
}

/// Runs a command and returns its output.
///
/// # Errors
///
/// Returns an error if the language's text can't be read.
pub fn run(arguments: &Arguments) -> Result<String, TextError> {
    let texts = Texts::load(arguments.lang)?;
    match arguments.command {
        Command::About => {
            let title = texts.text("app-title", &[])?;
            let version = texts.text("app-version", &[("version", app::about().version)])?;
            Ok(format!("{title}\n{version}"))
        }
    }
}
