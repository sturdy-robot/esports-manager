// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where to refactor first.

use std::fmt::Write;

use crate::coverage::Report;
use crate::files::Source;

const SHOWN: usize = 10;

pub(crate) fn summary(sources: &[Source], report: &Report) -> String {
    let mut sizes: Vec<(usize, &str)> = sources
        .iter()
        .filter(|source| source.has_extension(&["rs", "ts", "tsx"]))
        .map(|source| (source.text.lines().count(), source.path.as_str()))
        .collect();
    sizes.sort_by(|a, b| b.cmp(a));
    let mut covered: Vec<(f64, &str)> = report
        .iter()
        .map(|(path, lines)| (lines.percent(), path.as_str()))
        .filter(|(percent, _)| *percent < 100.0)
        .collect();
    covered.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut text = String::from("Longest files\n");
    for (lines, path) in sizes.iter().take(SHOWN) {
        // Writing to a String can't fail.
        let _ = writeln!(text, "{lines:>6} lines  {path}");
    }
    text.push_str("\nLeast covered Rust files\n");
    for (percent, path) in covered.iter().take(SHOWN) {
        let _ = writeln!(text, "{percent:>6.1}%       {path}");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::summary;
    use crate::coverage::Report;
    use crate::files::source;

    #[test]
    fn the_longest_file_comes_first() {
        let sources = [
            source("a.rs", "1\n"),
            source("b.ts", "1\n2\n"),
            source("c.md", "1\n2\n3\n"),
        ];
        let text = summary(&sources, &Report::new());
        assert!(text.find("b.ts").unwrap() < text.find("a.rs").unwrap());
        assert!(!text.contains("c.md"));
    }
}
