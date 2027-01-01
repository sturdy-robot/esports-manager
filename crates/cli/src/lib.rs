// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Plays and scripts the game without a window (ADR 0001).

mod stage_texts;
mod texts;
mod validate;

use std::path::PathBuf;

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
    /// Check that a world has no mistakes.
    Validate {
        /// The folder of each package. A later one replaces parts of an earlier one.
        #[arg(required = true)]
        folders: Vec<PathBuf>,
    },
}

/// What a command has to say.
#[derive(Debug, PartialEq, Eq)]
pub struct Output {
    /// The text for the user.
    pub text: String,
    /// Scripts stop when this is false.
    pub succeeded: bool,
}

/// Runs a command and returns its output.
///
/// # Errors
///
/// Returns an error if the language's text can't be read.
pub fn run(arguments: Arguments) -> Result<Output, TextError> {
    let texts = Texts::load(arguments.lang)?;
    match arguments.command {
        Command::About => {
            let title = texts.text("app-title", &[])?;
            let version = texts.text("app-version", &[("version", app::about().version.into())])?;
            Ok(Output {
                text: format!("{title}\n{version}"),
                succeeded: true,
            })
        }
        Command::Validate { folders } => validate::validate(&texts, folders),
    }
}
