// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Links between spec scenarios and tests (ADR 0008).

use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;
use regex::Regex;

use crate::files::Source;

struct Scenario<'a> {
    path: &'a str,
    needs_test: bool,
    withdrawn: bool,
}

pub(crate) fn check(sources: &[Source]) -> Result<Vec<String>> {
    let mut problems = Vec::new();
    let scenarios = scenarios(sources, &mut problems)?;
    let mut tested = BTreeSet::new();
    let marker = Regex::new(r"\bspec: ([A-Z]+-\d{3})\b")?;
    for source in sources.iter().filter(|source| is_test_code(source)) {
        for found in marker.captures_iter(&source.text) {
            let id = found[1].to_owned();
            if scenarios.get(&id).is_none_or(|scenario| scenario.withdrawn) {
                problems.push(format!("{}: no scenario {id}", source.path));
            }
            tested.insert(id);
        }
    }
    let untested = scenarios
        .iter()
        .filter(|(id, scenario)| scenario.needs_test && !tested.contains(*id));
    problems.extend(untested.map(|(id, scenario)| format!("{}: {id} has no test", scenario.path)));
    Ok(problems)
}

fn scenarios<'a>(
    sources: &'a [Source],
    problems: &mut Vec<String>,
) -> Result<BTreeMap<String, Scenario<'a>>> {
    let heading = Regex::new(r"(?m)^### ([A-Z]+-\d{3}): (.*)$")?;
    let status = Regex::new(r"(?m)^- \*\*Status:\*\* (\w+)\s*$")?;
    let mut all = BTreeMap::new();
    for source in sources.iter().filter(|source| is_spec(source)) {
        let Some(status) = status.captures(&source.text) else {
            problems.push(format!("{}: no valid **Status:** line", source.path));
            continue;
        };
        let implemented = match &status[1] {
            "Draft" | "Accepted" => false,
            "Implemented" => true,
            other => {
                problems.push(format!("{}: unknown status {other}", source.path));
                continue;
            }
        };
        for found in heading.captures_iter(&source.text) {
            let id = found[1].to_owned();
            let withdrawn = found[2].contains("(Withdrawn)");
            let needs_test = implemented && !withdrawn;
            let scenario = Scenario {
                path: &source.path,
                needs_test,
                withdrawn,
            };
            if let Some(first) = all.insert(id.clone(), scenario) {
                problems.push(format!("{}: {id} is also in {}", source.path, first.path));
            }
        }
    }
    Ok(all)
}

fn is_spec(source: &Source) -> bool {
    source.path.strip_prefix("docs/specs/").is_some_and(|name| {
        source.has_extension(&["md"]) && name != "README.md" && name != "TEMPLATE.md"
    })
}

fn is_test_code(source: &Source) -> bool {
    source.has_extension(&["rs", "ts", "tsx"]) && !source.path.starts_with("xtask/")
}

#[cfg(test)]
mod tests {
    use super::check;
    use crate::files::source;

    fn problems(status: &str, scenarios: &str, test: &str) -> usize {
        let spec = format!("- **Status:** {status}\n\n{scenarios}");
        check(&[
            source("docs/specs/a.md", &spec),
            source("src/a.test.ts", test),
        ])
        .unwrap()
        .len()
    }

    const ONE: &str = "### DEMO-001: Works\n";

    #[test]
    fn an_implemented_scenario_needs_a_test() {
        assert_eq!(problems("Implemented", ONE, ""), 1);
        assert_eq!(problems("Implemented", ONE, "// spec: DEMO-001"), 0);
        assert_eq!(problems("Accepted", ONE, ""), 0);
    }

    #[test]
    fn a_test_needs_a_real_scenario() {
        assert_eq!(problems("Accepted", ONE, "// spec: DEMO-002"), 1);
        let gone = "### DEMO-001: Works (Withdrawn)\n";
        assert_eq!(problems("Implemented", gone, "// spec: DEMO-001"), 1);
        assert_eq!(problems("Implemented", gone, ""), 0);
    }

    #[test]
    fn a_scenario_number_is_used_once() {
        assert_eq!(problems("Draft", &ONE.repeat(2), ""), 1);
    }

    #[test]
    fn a_spec_needs_a_known_status() {
        assert_eq!(problems("Done", ONE, ""), 1);
    }
}
