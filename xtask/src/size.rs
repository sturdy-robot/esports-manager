// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The limit on the length of a Rust file.

use crate::files::Source;

pub(crate) fn check(limit: usize, sources: &[Source]) -> Vec<String> {
    sources
        .iter()
        .filter(|source| source.has_extension(&["rs"]) && !source.path.contains("/tests/"))
        .filter_map(|source| {
            let lines = source.text.lines().count();
            (lines > limit).then(|| format!("{}: {lines} lines, the limit is {limit}", source.path))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::check;
    use crate::files::source;

    #[test]
    fn a_long_file_fails_unless_it_is_a_test() {
        let long = "x\n".repeat(11);
        let sources = [
            source("crates/app/src/a.rs", &long),
            source("crates/app/tests/a.rs", &long),
            source("crates/app/src/b.rs", "x\n"),
        ];
        assert_eq!(check(10, &sources).len(), 1);
    }
}
