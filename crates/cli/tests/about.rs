// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Runs the real `esm` binary.

use std::io;
use std::process::Command;

fn esm(arguments: &[&str]) -> io::Result<String> {
    let output = Command::new(env!("CARGO_BIN_EXE_esm"))
        .args(arguments)
        .output()?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[test]
fn shows_the_title_and_version_in_english() {
    let expected = format!("eSports Manager\nVersion {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(esm(&["about"]).unwrap(), expected);
}

#[test]
fn shows_the_version_in_portuguese() {
    let output = esm(&["--lang", "pt-BR", "about"]).unwrap();
    assert!(output.contains("Versão "));
}
