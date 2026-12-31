// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::cmp::Reverse;
use std::collections::BTreeMap;

use domain::{PlayerId, TeamId};

use crate::{Player, Role, RoleId};

/// The part of a world that only a MOBA has. Every role a player has exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Content {
    /// The jobs in a line-up.
    pub roles: BTreeMap<RoleId, Role>,
    /// Every player, with or without a team.
    pub players: BTreeMap<PlayerId, Player>,
}

/// A player of a team, with how good they are at their role.
#[derive(Debug, Clone, Copy)]
pub struct Member<'a> {
    /// Their id.
    pub id: &'a PlayerId,
    /// The player.
    pub player: &'a Player,
    /// From 1 to 99.
    pub ovr: u32,
}

impl Content {
    /// The players of a team, in the order of their roles. The best of each role
    /// comes first.
    #[must_use]
    pub fn squad(&self, team: &TeamId) -> Vec<Member<'_>> {
        let mut squad: Vec<(u8, Member<'_>)> = self
            .players
            .iter()
            .filter(|(_, player)| player.team.as_ref() == Some(team))
            .filter_map(|(id, player)| {
                let role = self.roles.get(&player.role)?;
                let ovr = role.ovr(&player.skills);
                Some((role.place, Member { id, player, ovr }))
            })
            .collect();
        squad.sort_by_key(|(place, member)| (*place, &member.player.role, Reverse(member.ovr)));
        squad.into_iter().map(|(_, member)| member).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use domain::{Country, Name, Person, Skill};

    use super::Content;
    use crate::skills::all;
    use crate::{Player, Role, Weights};

    fn player(team: Option<&str>, role: &str, skill: i64) -> Player {
        Player {
            person: Person {
                nickname: Name::new("Someone").unwrap(),
                born: "2006-03-14".parse().unwrap(),
                country: Country::new("BR").unwrap(),
                languages: BTreeMap::new(),
            },
            team: team.map(|team| team.parse().unwrap()),
            role: role.parse().unwrap(),
            skills: all(Skill::new(skill).unwrap()),
        }
    }

    #[test]
    fn a_squad_goes_by_role_and_then_by_ovr() {
        let role = |place| Role {
            place,
            weights: Weights::new(all(1)).unwrap(),
        };
        let players = [
            ("player:a", player(Some("team:us"), "role:mid", 60)),
            ("player:b", player(Some("team:us"), "role:mid", 80)),
            ("player:c", player(Some("team:us"), "role:top", 50)),
            ("player:d", player(Some("team:them"), "role:top", 90)),
            ("player:e", player(None, "role:top", 90)),
        ];
        let content = Content {
            roles: [("role:mid", 2), ("role:top", 1)]
                .map(|(id, place)| (id.parse().unwrap(), role(place)))
                .into(),
            players: players
                .map(|(id, player)| (id.parse().unwrap(), player))
                .into(),
        };
        let squad: Vec<(String, u32)> = content
            .squad(&"team:us".parse().unwrap())
            .iter()
            .map(|member| (member.id.to_string(), member.ovr))
            .collect();
        let expected = [("player:c", 50), ("player:b", 80), ("player:a", 60)];
        assert_eq!(squad, expected.map(|(id, ovr)| (id.to_owned(), ovr)));
    }
}
