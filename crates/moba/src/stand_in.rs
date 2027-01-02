// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Makes the record of games whose winner is already known.
//!
//! This stands in for the match engine. It says how a game went, and never
//! changes who won it.

mod performer;

use domain::{BestOf, Chance, Morale, PlayerId};
use rand::{Rng, RngExt};

use crate::record::{Attempt, BadCall, GameRecord, Lead, TeamRecord};
use crate::{LineUp, Member};
use performer::{Moment, Performer};

/// A game between equal teams takes about this many minutes.
const EVEN_MINUTES: u32 = 33;

/// No game is shorter than this.
const LEAST_MINUTES: u32 = 18;

/// How often the winner comes back from far behind, out of a thousand.
const COMES_BACK: u32 = 120;

/// No game has more kills than this.
const MOST_KILLS: u32 = 99;

/// A lead that is big enough to throw away.
const WINNING: u32 = 2000;

/// A match that is over, with the winner of each game.
pub struct Series<'a> {
    /// Who played, in the order of the match.
    pub teams: (&'a LineUp<'a>, &'a LineUp<'a>),
    /// How long it could be.
    pub best_of: BestOf,
    /// How often the first team wins a game.
    pub chance: Chance,
    /// Whether the first team won each game, in order.
    pub first_wins: &'a [bool],
}

impl Series<'_> {
    /// Says how each game went.
    pub fn records(
        &self,
        morale: impl Fn(&PlayerId) -> Morale,
        random: &mut impl Rng,
    ) -> Vec<GameRecord> {
        let (first, second) = self.teams;
        // Whether each starter is still upset about the game before.
        let mut tilted = (calm(first), calm(second));
        let mut records = Vec::new();
        for (number, has_first_won) in (1..).zip(self.first_wins.iter().copied()) {
            let moment = |has_won| Moment {
                has_won,
                decides_all: decides_all(number, self.best_of),
            };
            let players = (
                perform(first, &tilted.0, moment(has_first_won), &morale, random),
                perform(second, &tilted.1, moment(!has_first_won), &morale, random),
            );
            tilted = (
                upset(first, has_first_won, random),
                upset(second, !has_first_won, random),
            );
            let chance = if has_first_won {
                self.chance
            } else {
                self.chance.against()
            };
            let losing = if has_first_won { second } else { first };
            let story = play(swap(players, !has_first_won), losing, chance, random);
            records.push(GameRecord {
                minutes: story.minutes,
                has_first_won,
                teams: swap(story.teams, !has_first_won),
                bad_call: story.bad_call,
            });
        }
        records
    }
}

fn swap<T>((first, second): (T, T), is_wanted: bool) -> (T, T) {
    if is_wanted {
        (second, first)
    } else {
        (first, second)
    }
}

/// How a game went, with the winner first.
struct Story {
    minutes: u32,
    teams: (TeamRecord, TeamRecord),
    bad_call: Option<BadCall>,
}

/// Plays a game with the winner first. `chance` is the one that it had.
fn play(
    (mut winners, mut losers): (Vec<Performer<'_>>, Vec<Performer<'_>>),
    losing: &LineUp<'_>,
    chance: Chance,
    random: &mut impl Rng,
) -> Story {
    let has_come_back = Chance::out_of_1000(COMES_BACK).happens(random);
    let minutes = minutes(chance, has_come_back, random);
    let rate = random.random_range(10..=60) + random.random_range(10..=55);
    let kills = (minutes * rate / 100).min(MOST_KILLS);
    let share = if has_come_back {
        random.random_range(48..=60)
    } else {
        random.random_range(52..=72) + chance.times() / 100
    };
    let won = kills * share / 100;
    performer::fight(&mut winners, &mut losers, won, random);
    performer::fight(&mut losers, &mut winners, kills - won, random);
    performer::finish(&mut winners, &losers, random);
    performer::finish(&mut losers, &winners, random);

    let most = minutes * 3;
    let lead = Lead {
        gold: random.random_range(most / 2..=most) * 100,
        minute: random.random_range(minutes * 3 / 4..=minutes),
    };
    let hundreds = if has_come_back {
        random.random_range(50..=90)
    } else {
        random.random_range(0..=30)
    };
    let other_lead = (hundreds > 0).then(|| Lead {
        gold: hundreds * 100,
        minute: random.random_range(minutes / 4..=minutes * 2 / 3),
    });
    let bad_call = other_lead.and_then(|lead| bad_call(calling(losing), lead, random));
    Story {
        minutes,
        teams: (
            TeamRecord {
                lead: Some(lead),
                players: performer::lines(&winners, &losers, true),
            },
            TeamRecord {
                lead: other_lead,
                players: performer::lines(&losers, &winners, false),
            },
        ),
        bad_call,
    }
}

fn calm(line_up: &LineUp<'_>) -> Vec<bool> {
    line_up.starters.iter().map(|_| false).collect()
}

/// Who can't forget the game that they have just lost.
fn upset(line_up: &LineUp<'_>, has_won: bool, random: &mut impl Rng) -> Vec<bool> {
    let is_upset = |member: &Member<'_>| {
        let resistance = u32::from(member.player.skills.general.tilt_resistance);
        !has_won && Chance::out_of_1000((100 - resistance) * 6).happens(random)
    };
    line_up.starters.iter().map(is_upset).collect()
}

fn perform<'a>(
    line_up: &LineUp<'a>,
    tilted: &[bool],
    moment: Moment,
    morale: &impl Fn(&PlayerId) -> Morale,
    random: &mut impl Rng,
) -> Vec<Performer<'a>> {
    let members = line_up.starters.iter().zip(tilted);
    members
        .map(|(member, is_tilted)| {
            let points = morale(member.id).step().ovr();
            Performer::new(member, points, *is_tilted, moment, random)
        })
        .collect()
}

/// Whether a game decides the match. A single game isn't more than any other.
fn decides_all(number: u8, best_of: BestOf) -> bool {
    number > 1 && number == best_of.games()
}

/// How long a game takes.
fn minutes(chance: Chance, has_come_back: bool, random: &mut impl Rng) -> u32 {
    let rolls: u32 = (0..3).map(|_| random.random_range(0..=8)).sum();
    let longer = if has_come_back { 4 } else { 0 };
    // The rolls are 12 on average.
    (usual_minutes(chance) + rolls + longer)
        .saturating_sub(12)
        .max(LEAST_MINUTES)
}

/// How long a game takes on average. A favourite takes less time. A winner who
/// wasn't one needs as long as between equal teams.
fn usual_minutes(chance: Chance) -> u32 {
    // The match spec has 33, 29 and 25 minutes for 50%, 80% and 95%.
    let ahead = chance.times().saturating_sub(500);
    let sooner = if ahead <= 300 {
        ahead * 4 / 300
    } else {
        4 + (ahead - 300) * 4 / 150
    };
    EVEN_MINUTES - sooner
}

/// How well a team decides together. Its best caller speaks for it.
fn calling(team: &LineUp<'_>) -> u32 {
    let calling = team.starters.iter().map(|member| {
        let skills = &member.player.skills;
        u32::midpoint(
            u32::from(skills.general.communication),
            u32::from(skills.game_sense),
        )
    });
    calling.max().unwrap_or(0)
}

/// The worse a team decides, the more often a decision loses a game that was
/// going well. It comes soon after the team was the furthest ahead.
fn bad_call(calling: u32, lead: Lead, random: &mut impl Rng) -> Option<BadCall> {
    let times = 100_u32.saturating_sub(calling) * 7;
    if lead.gold < WINNING || !Chance::out_of_1000(times).happens(random) {
        return None;
    }
    let attempt = Attempt::ALL.get(random.random_range(0..Attempt::ALL.len()))?;
    Some(BadCall {
        minute: lead.minute + random.random_range(1..=3),
        attempt: *attempt,
        gold: lead.gold + random.random_range(5..=20) * 100,
    })
}

#[cfg(test)]
mod tests;
