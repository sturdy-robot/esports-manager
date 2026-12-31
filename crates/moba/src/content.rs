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

/// Who plays for a team, and who waits.
#[derive(Debug, Clone)]
pub struct LineUp<'a> {
    /// One player for each role that has any.
    pub starters: Vec<Member<'a>>,
    /// Everyone else.
    pub substitutes: Vec<Member<'a>>,
}

/// A player of a team, with how good they are at their role.
#[derive(Debug, Clone, Copy)]
pub struct Member<'a> {
    /// Their id.
    pub id: &'a PlayerId,
    /// The player.
    pub player: &'a Player,
    /// The role they play.
    pub role: &'a Role,
    /// From 1 to 99.
    pub ovr: u32,
}

impl Content {
    /// The line-up of a team whose coach hasn't chosen one: the best player in
    /// each role starts. The first id wins a tie. Both lists go by role.
    #[must_use]
    pub fn best_line_up(&self, team: &TeamId) -> LineUp<'_> {
        let mut squad: Vec<Member<'_>> = self
            .players
            .iter()
            .filter(|(_, player)| player.team.as_ref() == Some(team))
            .filter_map(|(id, player)| {
                let role = self.roles.get(&player.role)?;
                let ovr = role.ovr(&player.skills);
                Some(Member {
                    id,
                    player,
                    role,
                    ovr,
                })
            })
            .collect();
        squad.sort_by_key(|member| {
            let role = (member.role.place, &member.player.role);
            (role, Reverse(member.ovr), member.id)
        });
        let mut taken = None;
        let (starters, substitutes) = squad.into_iter().partition(|member| {
            let role = Some(&member.player.role);
            let is_first = taken != role;
            taken = role;
            is_first
        });
        LineUp {
            starters,
            substitutes,
        }
    }
}

impl LineUp<'_> {
    /// How good the team is: the average of its starters, where half a point
    /// rounds up. A team without players has none.
    #[must_use]
    pub fn ovr(&self) -> Option<u32> {
        let sum: u32 = self.starters.iter().map(|member| member.ovr).sum();
        let count = u32::try_from(self.starters.len()).ok()?;
        (sum + count / 2).checked_div(count)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use domain::{Country, Name, Person, Pronouns, Skill};

    use super::{Content, Member};
    use crate::{Player, Role, Skills, Weights};

    fn player(team: Option<&str>, role: &str, skill: i64) -> Player {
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

    fn content(players: &[(&str, Player)]) -> Content {
        let role = |place| Role {
            name: Name::new("Role").unwrap(),
            place,
            weights: Weights::new(Skills::all(1)).unwrap(),
        };
        Content {
            roles: [("role:mid", 2), ("role:top", 1)]
                .map(|(id, place)| (id.parse().unwrap(), role(place)))
                .into(),
            players: players
                .iter()
                .map(|(id, player)| (id.parse().unwrap(), player.clone()))
                .collect(),
        }
    }

    fn ids(members: &[Member<'_>]) -> Vec<String> {
        members.iter().map(|member| member.id.to_string()).collect()
    }

    // spec: MTCH-009
    #[test]
    fn the_best_player_in_each_role_starts() {
        let content = content(&[
            ("player:a", player(Some("team:us"), "role:mid", 60)),
            ("player:b", player(Some("team:us"), "role:mid", 80)),
            ("player:c", player(Some("team:us"), "role:top", 50)),
            ("player:d", player(Some("team:them"), "role:top", 90)),
            ("player:e", player(None, "role:top", 90)),
            ("player:f", player(Some("team:us"), "role:top", 40)),
        ]);
        let line_up = content.best_line_up(&"team:us".parse().unwrap());
        assert_eq!(ids(&line_up.starters), ["player:c", "player:b"]);
        assert_eq!(ids(&line_up.substitutes), ["player:f", "player:a"]);
        assert_eq!(line_up.starters.first().unwrap().ovr, 50);
    }

    #[test]
    fn a_team_is_as_good_as_its_starters() {
        let ovr = |players: &[(&str, Player)]| {
            let content = content(players);
            content.best_line_up(&"team:us".parse().unwrap()).ovr()
        };
        let us = |role, skill| player(Some("team:us"), role, skill);
        let (top, mid) = (us("role:top", 80), us("role:mid", 75));
        let waiting = us("role:mid", 1);
        assert_eq!(
            ovr(&[("player:a", top.clone()), ("player:b", mid)]),
            Some(78)
        );
        assert_eq!(
            ovr(&[
                ("player:a", top),
                ("player:b", us("role:mid", 74)),
                ("player:c", waiting)
            ]),
            Some(77)
        );
        assert_eq!(ovr(&[]), None);
    }

    // spec: MTCH-010
    #[test]
    fn a_tie_goes_to_the_first_id_and_an_empty_role_stays_empty() {
        let content = content(&[
            ("player:b", player(Some("team:us"), "role:mid", 70)),
            ("player:a", player(Some("team:us"), "role:mid", 70)),
        ]);
        let line_up = content.best_line_up(&"team:us".parse().unwrap());
        assert_eq!(ids(&line_up.starters), ["player:a"]);
        assert_eq!(ids(&line_up.substitutes), ["player:b"]);
    }
}
