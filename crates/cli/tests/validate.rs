// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Runs `esm validate` on real folders.

use std::io;
use std::process::{Command, Output};

const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/tests/sample");

fn validate(language: &str, folder: &str) -> io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_esm"))
        .args(["--lang", language, "validate", folder])
        .output()
}

// spec: PKGE-001
#[test]
fn a_good_world_shows_what_it_has() {
    let output = validate("en", SAMPLE).unwrap();
    assert!(output.status.success());
    let expected = "Sample 1.0
Authors: Pedrenrique G. Guimarães
Licence: GPL-3.0-or-later

2 teams, 11 players
No problems found.
";
    assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
}

#[test]
fn a_bad_world_fails_in_the_language_of_the_user() {
    let output = validate("pt-BR", "no-such-folder").unwrap();
    assert!(!output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(
        text.starts_with("no-such-folder: O jogo não consegue ler isto."),
        "{text}"
    );
}
