// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Line coverage from `cargo llvm-cov --json --summary-only`.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::files::Source;

#[derive(Deserialize)]
struct Raw {
    data: Vec<RawData>,
}

#[derive(Deserialize)]
struct RawData {
    files: Vec<RawFile>,
}

#[derive(Deserialize)]
struct RawFile {
    filename: String,
    summary: RawSummary,
}

#[derive(Deserialize)]
struct RawSummary {
    lines: Lines,
}

/// How many lines a file has, and how many a test ran.
#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Lines {
    count: u32,
    covered: u32,
}

impl Lines {
    pub(crate) fn percent(self) -> f64 {
        if self.count == 0 {
            100.0
        } else {
            100.0 * f64::from(self.covered) / f64::from(self.count)
        }
    }
}

/// Coverage by path from the repository root.
pub(crate) type Report = BTreeMap<String, Lines>;

pub(crate) fn read(path: &Path) -> Result<Report> {
    let text = fs::read_to_string(path)
        .with_context(|| format!("no coverage report at {}", path.display()))?;
    let root = std::env::current_dir()?;
    parse(&text, &root)
}

fn parse(text: &str, root: &Path) -> Result<Report> {
    let raw: Raw = serde_json::from_str(text).context("the coverage report is not valid")?;
    let files = raw.data.into_iter().flat_map(|data| data.files);
    Ok(files
        .filter_map(|file| {
            let path = Path::new(&file.filename).strip_prefix(root).ok()?;
            let path = path.to_string_lossy().replace('\\', "/");
            Some((path, file.summary.lines))
        })
        .collect())
}

pub(crate) fn check(
    minimums: &BTreeMap<String, f64>,
    report: &Report,
    sources: &[Source],
) -> Vec<String> {
    let mut problems = Vec::new();
    for (name, minimum) in minimums {
        let folder = match name.as_str() {
            "esports-manager" => "src-tauri/".to_owned(),
            other => format!("crates/{other}/"),
        };
        let total = report
            .iter()
            .filter(|(path, _)| path.starts_with(&folder))
            .fold(
                Lines {
                    count: 0,
                    covered: 0,
                },
                |sum, (_, lines)| Lines {
                    count: sum.count + lines.count,
                    covered: sum.covered + lines.covered,
                },
            );
        if total.count == 0 && sources.iter().any(|source| has_code(source, &folder)) {
            problems.push(format!(
                "{name}: the coverage report misses this crate, update cargo-llvm-cov"
            ));
        }
        // A crate with no code yet has nothing to cover.
        if total.percent() < *minimum {
            problems.push(format!(
                "{name}: {:.1}% of lines covered, the minimum is {minimum}%",
                total.percent()
            ));
        }
    }
    problems
}

/// True for a source file under `folder` that holds a function.
fn has_code(source: &Source, folder: &str) -> bool {
    source.path.starts_with(&format!("{folder}src/")) && source.text.contains("fn ")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::Path;

    use super::{Report, check, parse};
    use crate::files::source;

    fn problems(covered: u32) -> usize {
        let text = format!(
            r#"{{"data":[{{"files":[{{"filename":"/repo/crates/app/src/a.rs",
            "summary":{{"lines":{{"count":10,"covered":{covered}}}}}}}]}}]}}"#
        );
        let report = parse(&text, Path::new("/repo")).unwrap();
        let minimums = BTreeMap::from([("app".to_owned(), 90.0), ("db".to_owned(), 80.0)]);
        check(&minimums, &report, &[]).len()
    }

    #[test]
    fn code_missing_from_the_report_fails() {
        let minimums = BTreeMap::from([("db".to_owned(), 80.0)]);
        let sources = [source("crates/db/src/lib.rs", "pub fn open() {}")];
        assert_eq!(check(&minimums, &Report::new(), &sources).len(), 1);
    }

    #[test]
    fn a_crate_with_no_functions_passes() {
        let minimums = BTreeMap::from([("db".to_owned(), 80.0)]);
        let sources = [
            source("crates/db/src/lib.rs", "//! Saves."),
            source("crates/db/tests/a.rs", "fn helper() {}"),
        ];
        assert_eq!(check(&minimums, &Report::new(), &sources).len(), 0);
    }

    #[test]
    fn coverage_below_the_minimum_fails() {
        assert_eq!(problems(8), 1);
    }

    #[test]
    fn coverage_at_the_minimum_passes() {
        assert_eq!(problems(9), 0);
    }
}
