// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{Date, TeamId};
use serde::Serialize;
use specta::Type;

use crate::World;

/// What every page of a career shows around it.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct Career {
    /// The user's team.
    pub team: TeamSummary,
    /// The day it is in the game, such as `2027-02-10`.
    pub today: String,
}

/// What every mention of a team needs.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct TeamSummary {
    /// Its id, such as `team:jacare`.
    pub id: String,
    /// Its full name.
    pub name: String,
}

/// Shows a coach's career, or nothing if the world has no such team.
#[must_use]
pub fn career(world: &World, id: &TeamId, today: Date) -> Option<Career> {
    let team = world.teams.get(id)?;
    Some(Career {
        team: TeamSummary {
            id: id.to_string(),
            name: team.name.to_string(),
        },
        today: today.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use domain::{Name, Tag, Team};

    use super::{Career, TeamSummary, career};
    use crate::{GenreContent, World};

    fn world() -> World {
        let us = Team {
            name: Name::new("Us").unwrap(),
            tag: Tag::new("US").unwrap(),
        };
        World {
            packages: Vec::new(),
            teams: BTreeMap::from([("team:us".parse().unwrap(), us)]),
            genre: GenreContent::Moba(moba::Content {
                roles: BTreeMap::new(),
                players: BTreeMap::new(),
            }),
        }
    }

    #[test]
    fn a_career_has_a_team_and_a_day() {
        let today = "2027-02-10".parse().unwrap();
        let expected = Career {
            team: TeamSummary {
                id: "team:us".to_owned(),
                name: "Us".to_owned(),
            },
            today: "2027-02-10".to_owned(),
        };
        let career = career(&world(), &"team:us".parse().unwrap(), today);
        assert_eq!(career, Some(expected));
    }

    #[test]
    fn a_team_that_does_not_exist_has_no_career() {
        let today = "2027-02-10".parse().unwrap();
        let career = career(&world(), &"team:nobody".parse().unwrap(), today);
        assert_eq!(career, None);
    }
}
