// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Links between Markdown files, so documents and agent skills don't go stale.

use std::path::Path;

use anyhow::Result;
use regex::Regex;

use crate::files::Source;

pub(crate) fn check(sources: &[Source], exists: impl Fn(&Path) -> bool) -> Result<Vec<String>> {
    let link = Regex::new(r"\]\(([^)#\s]+)(?:#[^)]*)?\)")?;
    let mut problems = Vec::new();
    for source in sources
        .iter()
        .filter(|source| source.has_extension(&["md"]))
    {
        let folder = Path::new(&source.path).parent().unwrap_or(Path::new(""));
        for (number, line) in source.lines() {
            let targets = link.captures_iter(line).map(|found| found[1].to_owned());
            let broken = targets
                .filter(|target| !target.contains(':'))
                .filter(|target| !exists(&folder.join(target)));
            problems.extend(
                broken.map(|target| format!("{}:{number}: no file at `{target}`", source.path)),
            );
        }
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::check;
    use crate::files::source;

    fn problems(text: &str) -> usize {
        let exists = |path: &Path| path == Path::new("docs/../README.md");
        check(&[source("docs/a.md", text)], exists).unwrap().len()
    }

    #[test]
    fn a_link_to_a_missing_file_fails() {
        assert_eq!(problems("[a](../README.md) [b](gone.md)"), 1);
    }

    #[test]
    fn web_links_and_sections_are_not_files() {
        assert_eq!(
            problems("[a](https://example.org) [b](../README.md#top) [c](#here)"),
            0
        );
    }
}
