// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::Date;
use moba::{LineUp, Member};
use serde::Serialize;
use specta::Type;

use crate::{BrokenSave, GenreContent, Now, Save};

/// The user's own team, as the Squad screen shows it.
#[derive(Debug, PartialEq, Serialize, Type)]
pub struct Squad {
    /// One player for each role that has any, in the order of the roles.
    pub starters: Vec<SquadPlayer>,
    /// The other players, in the same order.
    pub substitutes: Vec<SquadPlayer>,
    /// Their mean age. A team without players has none.
    pub average_age: Option<f64>,
}

/// What every mention of a role needs.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct RoleSummary {
    /// Its id, such as `role:mid`.
    pub id: String,
    /// The name its package gives it.
    pub name: String,
}

/// One player of the squad.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct SquadPlayer {
    /// Their id, such as `player:pavio`.
    pub id: String,
    /// The name everyone knows them by.
    pub nickname: String,
    /// The role they play.
    pub role: RoleSummary,
    /// Their age today.
    pub age: i16,
    /// How good they are at their role. It is exact, because they are the user's.
    pub ovr: u32,
}

/// Shows the user's own team to them.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn squad(save: &mut impl Save) -> Result<Squad, BrokenSave> {
    let Now { today, team } = save.now()?;
    let GenreContent::Moba(content) = save.players_of(&team)?;
    let LineUp {
        starters,
        substitutes,
    } = content.best_line_up(&team);
    let show = |members: Vec<Member<'_>>| -> Vec<SquadPlayer> {
        members
            .iter()
            .map(|member| squad_player(member, today))
            .collect()
    };
    let (starters, substitutes) = (show(starters), show(substitutes));
    Ok(Squad {
        average_age: average(starters.iter().chain(&substitutes).map(|player| player.age)),
        starters,
        substitutes,
    })
}

fn squad_player(member: &Member<'_>, today: Date) -> SquadPlayer {
    SquadPlayer {
        id: member.id.to_string(),
        nickname: member.player.person.nickname.to_string(),
        role: RoleSummary {
            id: member.player.role.to_string(),
            name: member.role.name.to_string(),
        },
        age: member.player.person.age_on(today),
        ovr: member.ovr,
    }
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

    use domain::{Country, Name, Person, Skill};
    use moba::{Player, Role, Skills, Weights};

    use super::{RoleSummary, SquadPlayer, squad};
    use crate::save::fake::{Broken, OneTeam, broken};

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
            skills: Skills::all(Skill::new(86).unwrap()),
        }
    }

    fn save(players: &[(&str, Player)]) -> OneTeam {
        let role = Role {
            name: Name::new("Mid").unwrap(),
            place: 1,
            weights: Weights::new(Skills::all(1)).unwrap(),
        };
        let content = moba::Content {
            roles: BTreeMap::from([("role:mid".parse().unwrap(), role)]),
            players: players
                .iter()
                .map(|(id, player)| (id.parse().unwrap(), player.clone()))
                .collect(),
        };
        OneTeam::us(None, content)
    }

    #[test]
    fn a_squad_shows_what_a_coach_knows() {
        let mut save = save(&[
            ("player:a", player("Ana", "2006-03-14")),
            ("player:b", player("Bia", "2003-03-14")),
        ]);
        let squad = squad(&mut save).unwrap();
        assert_eq!(squad.average_age, Some(21.5));
        let ana = SquadPlayer {
            id: "player:a".to_owned(),
            nickname: "Ana".to_owned(),
            role: RoleSummary {
                id: "role:mid".to_owned(),
                name: "Mid".to_owned(),
            },
            age: 20,
            ovr: 86,
        };
        assert_eq!(squad.starters, [ana]);
        let waiting: Vec<&str> = squad
            .substitutes
            .iter()
            .map(|player| &*player.nickname)
            .collect();
        assert_eq!(waiting, ["Bia"]);
    }

    #[test]
    fn a_team_without_players_has_no_average_age() {
        let squad = squad(&mut save(&[])).unwrap();
        assert_eq!((squad.starters.len(), squad.average_age), (0, None));
    }

    #[test]
    fn a_damaged_save_has_no_squad() {
        assert_eq!(squad(&mut Broken), Err(broken()));
    }
}
