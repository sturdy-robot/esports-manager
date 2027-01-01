// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A player for tests.

use std::collections::BTreeMap;

use domain::{Country, Name, Person, Pronouns, Skill};

use crate::{Player, Skills};

/// Someone who is as good as `skill` at everything.
pub(crate) fn player(team: Option<&str>, role: &str, skill: i64) -> Player {
    Player {
        person: Person {
            nickname: Name::new("Someone").unwrap(),
            full_name: None,
            born: "2006-03-14".parse().unwrap(),
            pronouns: Pronouns::They,
            country: Country::new("BR").unwrap(),
            languages: BTreeMap::new(),
        },
        team: team.map(|team| team.parse().unwrap()),
        role: role.parse().unwrap(),
        skills: Skills::all(Skill::new(skill).unwrap()),
    }
}
