// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text that must not appear in some files.

use anyhow::Result;
use regex::Regex;

use crate::config::Forbidden;
use crate::files::Source;

pub(crate) fn check(rules: &[Forbidden], sources: &[Source]) -> Result<Vec<String>> {
    let mut problems = Vec::new();
    for rule in rules {
        let pattern = Regex::new(&rule.pattern)?;
        let covered = sources
            .iter()
            .filter(|source| rule.paths.iter().any(|path| source.path.starts_with(path)));
        for source in covered {
            problems.extend(source.lines().filter_map(|(number, line)| {
                let found = pattern.find(line)?.as_str().trim();
                Some(format!(
                    "{}:{number}: `{found}`: {}",
                    source.path, rule.reason
                ))
            }));
        }
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use super::check;
    use crate::config;
    use crate::files::source;

    fn problems(path: &str, text: &str) -> usize {
        let read = std::fs::read_to_string("../quality.toml").unwrap();
        let config: config::Config = toml::from_str(&read).unwrap();
        check(&config.forbidden, &[source(path, text)])
            .unwrap()
            .len()
    }

    #[test]
    fn genre_words_are_banned_only_in_domain() {
        assert_eq!(problems("crates/domain/src/a.rs", "struct Champion;"), 1);
        assert_eq!(
            problems("crates/domain/src/a.rs", "struct Championship;"),
            0
        );
        assert_eq!(problems("crates/moba/src/a.rs", "struct Champion;"), 0);
    }

    #[test]
    fn package_conversion_must_name_every_field() {
        let path = "crates/packages/src/convert/team.rs";
        assert_eq!(problems(path, "let Team { id, .. } = team;"), 1);
        assert_eq!(problems(path, "let Team { id, name } = team;"), 0);
    }

    #[test]
    fn styles_use_start_and_end() {
        let path = "src/screens/Home.tsx";
        assert_eq!(problems(path, r#"className="flex ml-4""#), 1);
        assert_eq!(problems(path, r#"className="md:text-left""#), 1);
        assert_eq!(problems(path, r#"className="flex ms-4 text-start""#), 0);
    }

    #[test]
    fn screens_avoid_what_the_safe_linux_path_cannot_draw() {
        let path = "src/screens/Home.tsx";
        assert_eq!(problems(path, r#"className="backdrop-blur-sm""#), 1);
        assert_eq!(problems(path, "document.startViewTransition(show);"), 1);
        assert_eq!(problems("src/styles/a.css", "backdrop-filter: none;"), 1);
        assert_eq!(problems(path, r#"className="bg-base-backdrop""#), 0);
    }

    #[test]
    fn components_use_tokens_for_colour() {
        assert_eq!(problems("src/components/A.tsx", r##"color="#ff0000""##), 1);
        assert_eq!(problems("src/styles/tokens.css", "--a: #ff0000;"), 0);
    }
}
