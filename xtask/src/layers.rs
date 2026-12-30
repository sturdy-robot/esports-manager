// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which crate may use which (ADR 0001).

use std::collections::BTreeSet;

use cargo_metadata::{Metadata, PackageId};

use crate::config::Config;

/// A workspace crate, what it asks for directly, and everything below it.
struct Member {
    name: String,
    direct: BTreeSet<String>,
    all: BTreeSet<String>,
}

pub(crate) fn check(config: &Config, metadata: &Metadata) -> Vec<String> {
    let members: Vec<Member> = metadata
        .workspace_packages()
        .iter()
        .filter(|package| package.name.as_str() != "xtask")
        .map(|package| Member {
            name: package.name.to_string(),
            direct: package
                .dependencies
                .iter()
                .map(|d| d.name.clone())
                .collect(),
            all: below(metadata, &package.id),
        })
        .collect();
    problems(config, &members)
}

/// The names of every normal dependency below a crate, at any depth.
fn below(metadata: &Metadata, root: &PackageId) -> BTreeSet<String> {
    let nodes = metadata.resolve.iter().flat_map(|resolve| &resolve.nodes);
    let nodes: Vec<_> = nodes.collect();
    let mut seen = BTreeSet::new();
    let mut waiting = vec![root];
    while let Some(id) = waiting.pop() {
        let Some(node) = nodes.iter().find(|node| node.id == *id) else {
            continue;
        };
        let normal = node.deps.iter().filter(|dependency| {
            let mut kinds = dependency.dep_kinds.iter();
            kinds.any(|kind| kind.kind == cargo_metadata::DependencyKind::Normal)
        });
        for dependency in normal {
            if seen.insert(&dependency.pkg) {
                waiting.push(&dependency.pkg);
            }
        }
    }
    seen.into_iter()
        .map(|id| metadata[id].name.to_string())
        .collect()
}

fn problems(config: &Config, members: &[Member]) -> Vec<String> {
    let names: BTreeSet<&str> = members.iter().map(|member| member.name.as_str()).collect();
    let mut problems = Vec::new();
    for member in members {
        let name = &member.name;
        let Some(allowed) = config.layers.get(name) else {
            problems.push(format!(
                "{name} is not in [layers]. A new crate needs an ADR."
            ));
            continue;
        };
        for used in member
            .direct
            .iter()
            .filter(|used| names.contains(used.as_str()))
        {
            if !allowed.contains(used) {
                problems.push(format!("{name} must not use {used} (ADR 0001)"));
            }
        }
        if config.banned.crates.contains(name) {
            let banned = config.banned.dependencies.iter();
            problems.extend(
                banned
                    .filter(|banned| member.all.contains(*banned))
                    .map(|banned| format!("{name} must not depend on {banned} (ADR 0001)")),
            );
        }
        let elsewhere = config.only_in.iter().filter(|(_, home)| *home != name);
        problems.extend(
            elsewhere
                .filter(|(dependency, _)| member.direct.contains(*dependency))
                .map(|(dependency, home)| format!("only {home} may use {dependency}, not {name}")),
        );
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::{Member, problems};
    use crate::config::Config;

    fn found(name: &str, direct: &[&str], all: &[&str]) -> Vec<String> {
        let read = std::fs::read_to_string("../quality.toml").unwrap();
        let config: Config = toml::from_str(&read).unwrap();
        let member = |name: &str, direct: &[&str], all: &[&str]| Member {
            name: name.to_owned(),
            direct: direct.iter().map(ToString::to_string).collect(),
            all: all.iter().map(ToString::to_string).collect(),
        };
        problems(
            &config,
            &[
                member(name, direct, all),
                member("app", &[], &[]),
                member("db", &[], &[]),
            ],
        )
    }

    #[test]
    fn an_allowed_dependency_passes() {
        assert_eq!(found("cli", &["app", "clap"], &["app", "clap"]).len(), 0);
    }

    #[test]
    fn an_outward_dependency_fails() {
        assert_eq!(found("domain", &["app"], &["app"]).len(), 1);
    }

    #[test]
    fn a_banned_crate_fails_at_any_depth() {
        assert_eq!(found("moba", &["helper"], &["helper", "tokio"]).len(), 1);
    }

    #[test]
    fn diesel_fails_outside_db() {
        assert_eq!(found("packages", &["diesel"], &["diesel"]).len(), 1);
    }

    #[test]
    fn an_unlisted_crate_fails() {
        assert_eq!(found("helpers", &[], &[]).len(), 1);
    }
}
