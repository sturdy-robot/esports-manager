// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{Date, Morale};
use moba::{LineUp, Member};
use serde::Serialize;
use specta::Type;

use crate::feelings::morale_of;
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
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
    /// How they feel. It is worth a few OVR points in a match.
    pub morale: MoraleStep,
}

/// How a player feels, from the worst to the best.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum MoraleStep {
    /// Much worse than usual.
    VeryLow,
    /// Worse than usual.
    Low,
    /// As usual.
    Okay,
    /// Better than usual.
    High,
    /// Much better than usual.
    VeryHigh,
}

impl From<Morale> for MoraleStep {
    fn from(morale: Morale) -> Self {
        match morale.step() {
            domain::MoraleStep::VeryLow => Self::VeryLow,
            domain::MoraleStep::Low => Self::Low,
            domain::MoraleStep::Okay => Self::Okay,
            domain::MoraleStep::High => Self::High,
            domain::MoraleStep::VeryHigh => Self::VeryHigh,
        }
    }
}

/// Shows the user's own team to them.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn squad(save: &mut impl Save) -> Result<Squad, BrokenSave> {
    let Now { today, team } = save.now()?;
    let GenreContent::Moba(content) = save.players_of(&team)?;
    let morale = save.morale()?;
    let LineUp {
        starters,
        substitutes,
    } = content.best_line_up(&team);
    let show = |members: Vec<Member<'_>>| -> Vec<SquadPlayer> {
        members
            .iter()
            .map(|member| squad_player(member, today, morale_of(&morale, member.id)))
            .collect()
    };
    let (starters, substitutes) = (show(starters), show(substitutes));
    Ok(Squad {
        average_age: average(starters.iter().chain(&substitutes).map(|player| player.age)),
        starters,
        substitutes,
    })
}

impl RoleSummary {
    pub(crate) fn new(member: &Member<'_>) -> Self {
        Self {
            id: member.player.role.to_string(),
            name: member.role.name.to_string(),
        }
    }
}

fn squad_player(member: &Member<'_>, today: Date, morale: Morale) -> SquadPlayer {
    SquadPlayer {
        id: member.id.to_string(),
        nickname: member.player.person.nickname.to_string(),
        role: RoleSummary::new(member),
        age: member.player.person.age_on(today),
        ovr: member.ovr,
        morale: morale.into(),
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
    use domain::Morale;
    use moba::Player;

    use super::{MoraleStep, RoleSummary, SquadPlayer, squad};
    use crate::save::fake::{Broken, OneTeam, broken};
    use crate::test_world::{content, player};

    fn save<const COUNT: usize>(players: [(&str, Player); COUNT]) -> OneTeam {
        OneTeam::us(None, content(players))
    }

    #[test]
    fn a_squad_shows_what_a_coach_knows() {
        let mut save = save([
            ("player:a", player("Ana", "2006-03-14", "team:us", 86)),
            ("player:b", player("Bia", "2003-03-14", "team:us", 86)),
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
            morale: MoraleStep::Okay,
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
    fn a_squad_shows_how_each_player_feels() {
        let mut save = save([("player:a", player("Ana", "2006-03-14", "team:us", 86))]);
        let mut shown = |points| {
            let id = "player:a".parse().unwrap();
            save.morale = [(id, Morale::new(points).unwrap())].into();
            squad(&mut save).unwrap().starters[0].morale
        };
        let steps = [0, 20, 40, 60, 80].map(&mut shown);
        let named = [
            MoraleStep::VeryLow,
            MoraleStep::Low,
            MoraleStep::Okay,
            MoraleStep::High,
            MoraleStep::VeryHigh,
        ];
        assert_eq!(steps, named);
        // It never changes the OVR that the user sees.
        assert_eq!(squad(&mut save).unwrap().starters[0].ovr, 86);
    }

    #[test]
    fn a_team_without_players_has_no_average_age() {
        let squad = squad(&mut save([])).unwrap();
        assert_eq!((squad.starters.len(), squad.average_age), (0, None));
    }

    #[test]
    fn a_damaged_save_has_no_squad() {
        assert_eq!(squad(&mut Broken), Err(broken()));
    }
}
