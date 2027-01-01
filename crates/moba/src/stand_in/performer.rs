// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What each player does in a game of the stand-in.

use domain::{Chance, Mark, PlayerId};
use rand::{Rng, RngExt};

use crate::Member;
use crate::record::PlayerRecord;

/// How often a player who can get each multi kill does, from the biggest. Out
/// of a thousand.
const MULTI_KILLS: [(u32, u32); 4] = [(5, 6), (4, 25), (3, 60), (2, 450)];

/// What a game means for a team.
#[derive(Clone, Copy)]
pub(super) struct Moment {
    pub(super) has_won: bool,
    /// Whether it is the last possible game of a longer match.
    pub(super) decides_all: bool,
}

impl Moment {
    /// How much better someone plays because of it.
    fn change(self, mentality: u32, is_tilted: bool) -> i32 {
        let result = if self.has_won { 6 } else { -6 };
        let tilt = if is_tilted { -14 } else { 0 };
        let pressure = if self.decides_all {
            i32::try_from(70_u32.saturating_sub(mentality) / 3).unwrap_or(0)
        } else {
            0
        };
        result + tilt - pressure
    }
}

/// A player during one game.
pub(super) struct Performer<'a> {
    id: &'a PlayerId,
    /// How good they are in this game, from 1.
    today: u32,
    /// How much better than usual that is.
    swing: i32,
    /// How much their role is about killing.
    hunts: u32,
    /// How much their role is about helping.
    helps: u32,
    kills: u32,
    deaths: u32,
    assists: u32,
    multi_kill: Option<u32>,
}

impl<'a> Performer<'a> {
    pub(super) fn new(
        member: &Member<'a>,
        morale: i32,
        is_tilted: bool,
        moment: Moment,
        random: &mut impl Rng,
    ) -> Self {
        let luck: i32 = (0..3).map(|_| random.random_range(-9..=9)).sum();
        let mentality = member.player.skills.general.mentality.into();
        let change = morale + luck + moment.change(mentality, is_tilted);
        let weights = member.role.weights.skills();
        let sum = |weights: &[u8]| weights.iter().copied().map(u32::from).sum::<u32>();
        let mechanics = [
            weights.laning,
            weights.farming,
            weights.reflexes,
            weights.accuracy,
            weights.kiting,
            weights.improvisation,
        ];
        let others = [
            weights.positioning,
            weights.objective_control,
            weights.game_sense,
        ];
        Self {
            id: member.id,
            today: member.ovr.saturating_add_signed(change).max(1),
            swing: change,
            hunts: 1 + 2 * sum(&mechanics) + sum(&others),
            helps: weights.support.into(),
            kills: 0,
            deaths: 0,
            assists: 0,
            multi_kill: None,
        }
    }

    /// How often a kill of the team is theirs.
    const fn threat(&self) -> u32 {
        self.hunts * self.today * self.today
    }

    /// How often they are the one who dies.
    const fn weakness(&self) -> u32 {
        let missing = 130_u32.saturating_sub(self.today);
        400 + missing * missing / 4
    }

    /// Compares what they did with what their role usually does. 50 is as
    /// expected.
    fn points(&self, team: &[Self], others: &[Self], has_won: bool) -> i64 {
        let (ours, theirs) = (kills(team), kills(others));
        let hunts: u32 = team.iter().map(|one| one.hunts).sum();
        let size = u32::try_from(team.len()).unwrap_or(u32::MAX);
        let usual_kills = ours * self.hunts * 10 / hunts.max(1);
        let usual_deaths = theirs * 10 / size.max(1);
        let took_part = (self.kills + self.assists) * 100 / ours.max(1);
        let more = |did: u32, usual: u32| i64::from(did) - i64::from(usual);
        50 + more(self.kills * 10, usual_kills) * 6 / 10
            + more(usual_deaths, self.deaths * 10) * 6 / 10
            + more(took_part, 60) / 3
            + i64::from(self.swing) / 2
            + if has_won { 7 } else { -7 }
            + if self.deaths == 0 { 6 } else { 0 }
    }
}

const fn mark(points: i64) -> Mark {
    match points {
        ..18 => Mark::Terrible,
        18..36 => Mark::Bad,
        36..64 => Mark::Good,
        64..90 => Mark::Awesome,
        90..115 => Mark::Excellent,
        115.. => Mark::Perfect,
    }
}

fn kills(team: &[Performer<'_>]) -> u32 {
    team.iter().map(|one| one.kills).sum()
}

/// Chooses someone. A higher weight is chosen more often.
fn choose<'p, 'a>(
    team: &'p mut [Performer<'a>],
    weight: impl Fn(&Performer<'a>) -> u32,
    random: &mut impl Rng,
) -> Option<&'p mut Performer<'a>> {
    let all: u32 = team.iter().map(&weight).sum();
    if all == 0 {
        return None;
    }
    let mut left = random.random_range(0..all);
    team.iter_mut().find(|one| {
        let own = weight(one);
        let is_it = left < own;
        left = left.saturating_sub(own);
        is_it
    })
}

/// Gives a team its kills, one at a time. So every kill is also a death.
pub(super) fn fight(
    killers: &mut [Performer<'_>],
    victims: &mut [Performer<'_>],
    count: u32,
    random: &mut impl Rng,
) {
    for _ in 0..count {
        let Some(killer) = choose(killers, Performer::threat, random).map(|one| one.id) else {
            return;
        };
        let Some(victim) = choose(victims, Performer::weakness, random) else {
            return;
        };
        victim.deaths += 1;
        for one in killers.iter_mut() {
            if one.id == killer {
                one.kills += 1;
            } else if Chance::out_of_1000(500 + one.helps * 40).happens(random) {
                one.assists += 1;
            }
        }
    }
}

/// Finds out who killed several in a row. Each of them is another opponent, so
/// it is never more than those who died.
pub(super) fn finish(team: &mut [Performer<'_>], others: &[Performer<'_>], random: &mut impl Rng) {
    let died = others.iter().filter(|one| one.deaths > 0).count();
    let died = u32::try_from(died).unwrap_or(u32::MAX);
    for one in team {
        one.multi_kill = multi_kill(one.kills.min(died), random);
    }
}

/// The most kills in a row of someone who could have got this many.
fn multi_kill(most: u32, random: &mut impl Rng) -> Option<u32> {
    let mut sizes = MULTI_KILLS.into_iter().filter(|(size, _)| *size <= most);
    sizes
        .find(|(_, times)| Chance::out_of_1000(*times).happens(random))
        .map(|(size, _)| size)
}

/// What the record keeps of a team.
pub(super) fn lines(
    team: &[Performer<'_>],
    others: &[Performer<'_>],
    has_won: bool,
) -> Vec<PlayerRecord> {
    let line = |one: &Performer<'_>| PlayerRecord {
        player: one.id.clone(),
        kills: one.kills,
        deaths: one.deaths,
        assists: one.assists,
        multi_kill: one.multi_kill,
        mark: mark(one.points(team, others, has_won)),
    };
    team.iter().map(line).collect()
}

#[cfg(test)]
mod tests;
