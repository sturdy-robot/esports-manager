// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks that no existing tool covers. `just check` runs them all.

mod config;
mod coverage;
mod files;
mod forbidden;
mod layers;
mod links;
mod messages;
mod quality;
mod size;
mod trace;

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::Result;
use clap::{Parser, Subcommand};

use config::Config;

#[derive(Parser)]
struct Arguments {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Layers, forbidden text, file size, messages, spec links and Markdown links.
    Check,
    /// Minimum coverage per crate, from a `cargo llvm-cov` JSON report.
    Coverage { report: PathBuf },
    /// The largest and least covered files, worst first.
    Quality { report: PathBuf },
}

fn check(config: &Config) -> Result<Vec<String>> {
    let sources = files::tracked()?;
    let mut problems = layers::check(config, &cargo_metadata::MetadataCommand::new().exec()?);
    problems.extend(forbidden::check(&config.forbidden, &sources)?);
    problems.extend(size::check(config.size.max_file_lines, &sources));
    problems.extend(messages::check(&sources)?);
    problems.extend(trace::check(&sources)?);
    problems.extend(links::check(&sources, Path::exists)?);
    Ok(problems)
}

fn main() -> Result<ExitCode> {
    let config = config::read()?;
    let mut out = io::stdout().lock();
    let problems = match Arguments::parse().command {
        Command::Check => check(&config)?,
        Command::Coverage { report } => coverage::check(
            &config.coverage,
            &coverage::read(&report)?,
            &files::tracked()?,
        ),
        Command::Quality { report } => {
            let summary = quality::summary(&files::tracked()?, &coverage::read(&report)?);
            write!(out, "{summary}")?;
            Vec::new()
        }
    };
    for problem in &problems {
        writeln!(out, "{problem}")?;
    }
    if problems.is_empty() {
        Ok(ExitCode::SUCCESS)
    } else {
        writeln!(out, "{} problem(s)", problems.len())?;
        Ok(ExitCode::FAILURE)
    }
}
