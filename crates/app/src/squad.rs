// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{Date, TeamId};
use serde::Serialize;
use specta::Type;

use crate::{GenreContent, World};

/// The user's own team, as the Squad screen shows it.
#[derive(Debug, PartialEq, Serialize, Type)]
pub struct Squad {
    /// The team.
    pub team: TeamSummary,
    /// Its players, by role. The best of each role comes first.
    pub players: Vec<SquadPlayer>,
    /// Their mean age. A team without players has none.
    pub average_age: Option<f64>,
}

/// What every mention of a team needs.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct TeamSummary {
    /// Its id, such as `team:jacare`.
    pub id: String,
    /// Its full name.
    pub name: String,
}

/// One player of the squad.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct SquadPlayer {
    /// Their id, such as `player:pavio`.
    pub id: String,
    /// The name everyone knows them by.
    pub nickname: String,
    /// The id of their role, such as `role:mid`.
    pub role: String,
    /// Their age today.
    pub age: i16,
    /// How good they are at their role. It is exact, because they are the user's.
    pub ovr: u32,
}

/// Shows a team to its own coach, or nothing if the world has no such team.
#[must_use]
pub fn squad(world: &World, id: &TeamId, today: Date) -> Option<Squad> {
    let team = world.teams.get(id)?;
    let GenreContent::Moba(content) = &world.genre;
    let players: Vec<SquadPlayer> = content
        .squad(id)
        .into_iter()
        .map(|member| SquadPlayer {
            id: member.id.to_string(),
            nickname: member.player.person.nickname.to_string(),
            role: member.player.role.to_string(),
            age: member.player.person.age_on(today),
            ovr: member.ovr,
        })
        .collect();
    Some(Squad {
        team: TeamSummary {
            id: id.to_string(),
            name: team.name.to_string(),
        },
        average_age: average(players.iter().map(|player| player.age)),
        players,
    })
}

fn average(ages: impl Iterator<Item = i16>) -> Option<f64> {
    let (sum, count) = ages.fold((0.0, 0.0), |(sum, count), age| {
        (sum + f64::from(age), count + 1.0)
    });
    (count > 0.0).then_some(sum / count)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use domain::{Country, GeneralSkills, Name, Person, Skill, Tag, Team};
    use moba::{Player, Role, Skills, Weights};

    use super::{SquadPlayer, TeamSummary, squad};
    use crate::{GenreContent, World};

    /// The same value for every skill.
    fn all<T: Copy>(value: T) -> Skills<T> {
        Skills {
            general: GeneralSkills {
                mentality: value,
                focus: value,
                tilt_resistance: value,
                communication: value,
            },
            laning: value,
            farming: value,
            reflexes: value,
            accuracy: value,
            kiting: value,
            positioning: value,
            improvisation: value,
            support: value,
            objective_control: value,
            game_sense: value,
        }
    }

    fn player(nickname: &str, born: &str) -> Player {
        Player {
            person: Person {
                nickname: Name::new(nickname).unwrap(),
                born: born.parse().unwrap(),
                country: Country::new("BR").unwrap(),
                languages: BTreeMap::new(),
            },
            team: Some("team:us".parse().unwrap()),
            role: "role:mid".parse().unwrap(),
            skills: all(Skill::new(86).unwrap()),
        }
    }

    fn world() -> World {
        let team = |name, tag| Team {
            name: Name::new(name).unwrap(),
            tag: Tag::new(tag).unwrap(),
        };
        let role = Role {
            place: 1,
            weights: Weights::new(all(1)).unwrap(),
        };
        World {
            packages: Vec::new(),
            teams: BTreeMap::from([
                ("team:us".parse().unwrap(), team("Us", "US")),
                ("team:new".parse().unwrap(), team("New", "NEW")),
            ]),
            genre: GenreContent::Moba(moba::Content {
                roles: BTreeMap::from([("role:mid".parse().unwrap(), role)]),
                players: BTreeMap::from([
                    ("player:a".parse().unwrap(), player("Ana", "2006-03-14")),
                    ("player:b".parse().unwrap(), player("Bia", "2003-03-14")),
                ]),
            }),
        }
    }

    #[test]
    fn a_squad_shows_what_a_coach_knows() {
        let today = "2027-02-10".parse().unwrap();
        let squad = squad(&world(), &"team:us".parse().unwrap(), today).unwrap();
        let team = TeamSummary {
            id: "team:us".to_owned(),
            name: "Us".to_owned(),
        };
        assert_eq!(squad.team, team);
        assert_eq!(squad.average_age, Some(21.5));
        let ana = SquadPlayer {
            id: "player:a".to_owned(),
            nickname: "Ana".to_owned(),
            role: "role:mid".to_owned(),
            age: 20,
            ovr: 86,
        };
        assert_eq!(squad.players[0], ana);
        assert_eq!(squad.players.len(), 2);
    }

    #[test]
    fn a_team_without_players_has_no_average_age() {
        let today = "2027-02-10".parse().unwrap();
        let squad = squad(&world(), &"team:new".parse().unwrap(), today).unwrap();
        assert_eq!((squad.players.len(), squad.average_age), (0, None));
    }

    #[test]
    fn a_team_that_does_not_exist_has_no_squad() {
        let today = "2027-02-10".parse().unwrap();
        assert_eq!(
            squad(&world(), &"team:nobody".parse().unwrap(), today),
            None
        );
    }
}
