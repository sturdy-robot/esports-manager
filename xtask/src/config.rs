// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The limits in `quality.toml`.

use std::collections::BTreeMap;
use std::fs;

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Config {
    pub(crate) layers: BTreeMap<String, Vec<String>>,
    pub(crate) banned: Banned,
    pub(crate) only_in: BTreeMap<String, String>,
    pub(crate) coverage: BTreeMap<String, f64>,
    pub(crate) size: Size,
    pub(crate) forbidden: Vec<Forbidden>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Banned {
    pub(crate) crates: Vec<String>,
    pub(crate) dependencies: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Size {
    pub(crate) max_file_lines: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Forbidden {
    pub(crate) paths: Vec<String>,
    pub(crate) pattern: String,
    pub(crate) reason: String,
}

pub(crate) fn read() -> Result<Config> {
    let text = fs::read_to_string("quality.toml").context("run this from the repository root")?;
    toml::from_str(&text).context("quality.toml is not valid")
}
