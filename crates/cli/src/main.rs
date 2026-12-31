// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `esm` command.

use std::io::{self, Write};
use std::process::ExitCode;

use clap::Parser;
use cli::Arguments;

fn main() -> anyhow::Result<ExitCode> {
    let output = cli::run(Arguments::parse())?;
    writeln!(io::stdout(), "{}", output.text)?;
    Ok(if output.succeeded {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
