// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use domain::{BestOf, Chance, Mark, Morale, Name, PlayerId, Skill};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use super::{Series, bad_call, calling, decides_all, minutes, usual_minutes};
use crate::record::{Attempt, BadCall, GameRecord, Lead};
use crate::test_player::player;
use crate::{LineUp, Member, Player, Role, Skills, Weights};

type Squad = Vec<(PlayerId, Player)>;

/// Two teams of five whose players are this good at everything.
struct Teams {
    roles: Vec<Role>,
    players: (Squad, Squad),
}

fn teams(first: i64, second: i64) -> Teams {
    let role = |place: u8, kills, support| {
        let weights = Skills {
            kiting: kills,
            accuracy: kills,
            reflexes: kills,
            support,
            ..Skills::all(1)
        };
        Role {
            name: Name::new("Role").unwrap(),
            place,
            weights: Weights::new(weights).unwrap(),
        }
    };
    let squad = |team: &str, skill| {
        (1..=5)
            .map(|number| {
                let id = format!("player:{team}{number}").parse().unwrap();
                (id, player(None, "role:mid", skill))
            })
            .collect()
    };
    Teams {
        roles: vec![
            role(1, 2, 1),
            role(2, 1, 2),
            role(3, 3, 1),
            role(4, 4, 1),
            role(5, 0, 8),
        ],
        players: (squad("a", first), squad("b", second)),
    }
}

impl Teams {
    fn line_up<'a>(&'a self, players: &'a [(PlayerId, Player)]) -> LineUp<'a> {
        let starters = players
            .iter()
            .zip(&self.roles)
            .map(|((id, player), role)| Member {
                id,
                player,
                role,
                ovr: role.ovr(&player.skills),
            });
        LineUp {
            starters: starters.collect(),
            substitutes: Vec::new(),
        }
    }

    /// Plays this match again and again.
    fn play(&self, count: u64, best_of: i64, chance: u32, wins: &[bool]) -> Vec<Vec<GameRecord>> {
        let (first, second) = (self.line_up(&self.players.0), self.line_up(&self.players.1));
        let series = Series {
            teams: (&first, &second),
            best_of: BestOf::new(best_of).unwrap(),
            chance: Chance::out_of_1000(chance),
            first_wins: wins,
        };
        (0..count)
            .map(|seed| {
                series.records(
                    |_| Morale::OKAY.into(),
                    &mut ChaCha8Rng::seed_from_u64(seed),
                )
            })
            .collect()
    }
}

fn skill(value: i64) -> Skill {
    Skill::new(value).unwrap()
}

/// How many of a thousand games fit.
fn of_1000(games: &[Vec<GameRecord>], fits: impl Fn(&GameRecord) -> bool) -> usize {
    let all = games.iter().flatten();
    let count = all.clone().count();
    all.filter(|game| fits(game)).count() * 1000 / count
}

// spec: MTCH-012
#[test]
fn the_numbers_add_up() {
    for game in teams(70, 70).play(2000, 1, 500, &[true]).iter().flatten() {
        let (first, second) = &game.teams;
        assert_eq!(first.kills(), second.deaths());
        assert_eq!(second.kills(), first.deaths());
        for (team, other) in [(first, second), (second, first)] {
            let died = other.players.iter().filter(|one| one.deaths > 0).count();
            for one in &team.players {
                let multi_kill = one.multi_kill.unwrap_or(0);
                assert!(multi_kill <= one.kills && multi_kill as usize <= died);
                assert!(one.kills + one.assists <= team.kills());
            }
        }
    }
}

// spec: MTCH-002
#[test]
fn one_sided_games_end_sooner() {
    let average = |chance| {
        let games = teams(70, 70).play(10_000, 1, chance, &[true]);
        let all: u32 = games.iter().flatten().map(|game| game.minutes).sum();
        all / 1000
    };
    let [even, better, best] = [500, 800, 950].map(average);
    assert!((320..=340).contains(&even), "{even}");
    assert!((280..=300).contains(&better), "{better}");
    assert!((240..=260).contains(&best), "{best}");
}

#[test]
fn the_same_numbers_give_the_same_record() {
    let teams = teams(70, 60);
    let wins = [true, false, true];
    assert_eq!(teams.play(5, 3, 600, &wins), teams.play(5, 3, 600, &wins));
}

#[test]
fn a_series_has_a_record_for_each_game() {
    let games = teams(70, 60).play(1, 3, 600, &[true, false, true]);
    let winners: Vec<bool> = games
        .iter()
        .flatten()
        .map(|game| game.has_first_won)
        .collect();
    assert_eq!(winners, [true, false, true]);
}

#[test]
fn nobody_plays_for_an_empty_team() {
    let teams = Teams {
        players: (Vec::new(), Vec::new()),
        ..teams(70, 70)
    };
    let games = teams.play(20, 1, 500, &[false]);
    assert!(games.iter().flatten().all(|game| game.kills() == 0));
}

#[test]
fn a_better_player_does_better() {
    let mut teams = teams(70, 70);
    teams.players.0.get_mut(2).unwrap().1.skills = Skills::all(skill(95));
    teams.players.0.get_mut(3).unwrap().1.skills = Skills::all(skill(45));
    let games = teams.play(1000, 1, 500, &[true]);
    let count = |place: usize, is_good: bool| {
        of_1000(&games, |game| {
            let mark = game.teams.0.players.get(place).unwrap().mark;
            if is_good {
                mark >= Mark::Awesome
            } else {
                mark <= Mark::Bad
            }
        })
    };
    assert!(count(2, true) > 2 * count(3, true));
    assert!(count(3, false) > 2 * count(2, false));
    // Anyone can have a bad day, and a good one.
    assert!(count(2, false) > 0 && count(3, true) > 0);
}

#[test]
fn the_best_marks_are_rare() {
    let games = teams(70, 70).play(2000, 1, 500, &[true]);
    let mut counts = BTreeMap::new();
    for game in games.iter().flatten() {
        for one in game.teams.0.players.iter().chain(&game.teams.1.players) {
            *counts.entry(one.mark).or_insert(0) += 1;
        }
    }
    // Out of 20,000 marks.
    let share = Mark::ALL.map(|mark| counts.get(&mark).copied().unwrap_or(0) / 200);
    let limits = [1..=6, 10..=20, 40..=60, 15..=30, 2..=5, 0..=1];
    for (share, limits) in share.iter().zip(limits) {
        assert!(limits.contains(share), "{share} {limits:?}");
    }
    assert!(counts.contains_key(&Mark::Perfect));
}

#[test]
fn a_support_helps_more_and_kills_less() {
    let games = teams(70, 70).play(500, 1, 500, &[true]);
    let sum = |place: usize, number: fn(&crate::PlayerRecord) -> u32| -> u32 {
        let all = games.iter().flatten();
        all.map(|game| number(game.teams.0.players.get(place).unwrap()))
            .sum()
    };
    assert!(sum(4, |one| one.kills) * 2 < sum(3, |one| one.kills));
    assert!(sum(4, |one| one.assists) > sum(3, |one| one.assists));
}

#[test]
fn remarkable_things_are_rare() {
    let games = teams(70, 70).play(4000, 1, 500, &[true]);
    let multi = |game: &GameRecord, size| {
        let mut all = game.teams.0.players.iter().chain(&game.teams.1.players);
        all.any(|one| one.multi_kill == Some(size))
    };
    let found = [
        of_1000(&games, |game| multi(game, 5)),
        of_1000(&games, |game| multi(game, 4)),
        of_1000(&games, |game| {
            game.teams.1.lead.is_some_and(|lead| lead.gold >= 5000)
        }),
        of_1000(&games, |game| game.bad_call.is_some()),
        of_1000(&games, |game| game.kills() > game.minutes),
        of_1000(&games, |game| game.kills() * 3 < game.minutes),
    ];
    // A pentakill, a quadra kill, a comeback, a bad call, a bloody game and a quiet one.
    let limits = [5..=20, 35..=75, 90..=150, 60..=120, 15..=60, 25..=75];
    for (found, limits) in found.iter().zip(limits) {
        assert!(limits.contains(found), "{found} {limits:?}");
    }
}

#[test]
fn a_favourite_ends_the_game_sooner() {
    let usual = |times| usual_minutes(Chance::out_of_1000(times));
    let minutes = [0, 500, 575, 800, 838, 950, 1000].map(usual);
    assert_eq!(minutes, [33, 33, 32, 29, 28, 25, 24]);
}

// spec: MTCH-014
#[test]
fn a_bad_call_needs_a_lead_and_a_weak_caller() {
    let calls = |calling, gold| -> Vec<BadCall> {
        let lead = Lead { gold, minute: 20 };
        let call = |seed| bad_call(calling, lead, &mut ChaCha8Rng::seed_from_u64(seed));
        (0..1000).filter_map(call).collect()
    };
    assert_eq!(calls(30, 1900), []);
    assert_eq!(calls(100, 9000), []);
    let weak = calls(30, 2000);
    assert!((440..=540).contains(&weak.len()), "{}", weak.len());
    assert!((110..=170).contains(&calls(80, 2000).len()));
    for call in &weak {
        assert!((21..=23).contains(&call.minute), "{call:?}");
        assert!((2500..=4000).contains(&call.gold), "{call:?}");
    }
    let has = |attempt| weak.iter().any(|call| call.attempt == attempt);
    assert!(Attempt::ALL.into_iter().all(has));
}

#[test]
fn the_best_caller_speaks_for_the_team() {
    let mut teams = teams(40, 70);
    assert_eq!(calling(&teams.line_up(&teams.players.0)), 40);
    let caller = &mut teams.players.0.get_mut(1).unwrap().1.skills;
    caller.general.communication = skill(90);
    caller.game_sense = skill(70);
    assert_eq!(calling(&teams.line_up(&teams.players.0)), 80);
}

#[test]
fn a_game_is_told_in_its_own_time() {
    for game in teams(70, 30).play(2000, 1, 500, &[true]).iter().flatten() {
        let (winner, loser) = (game.teams.0.lead.unwrap(), game.teams.1.lead);
        assert!(winner.minute <= game.minutes && winner.minute * 4 + 4 > game.minutes * 3);
        let most = game.minutes * 300;
        assert!(
            winner.gold <= most && winner.gold * 2 + 200 > most,
            "{winner:?}"
        );
        if let Some(lead) = loser {
            assert!(
                lead.gold > 0 && lead.minute * 3 <= game.minutes * 2,
                "{lead:?}"
            );
        }
        if let Some(call) = game.bad_call {
            assert!(call.minute > loser.unwrap().minute && call.minute < game.minutes);
        }
    }
}

#[test]
fn someone_who_tilts_gets_worse_after_a_defeat() {
    let bad = |resistance| {
        let mut teams = teams(70, 70);
        for (_, player) in &mut teams.players.1 {
            player.skills.general.tilt_resistance = skill(resistance);
        }
        let games = teams.play(2000, 5, 500, &[true, true, true]);
        let last = games.iter().filter_map(|games| games.last());
        let players = last.flat_map(|game| &game.teams.1.players);
        players.filter(|one| one.mark <= Mark::Bad).count()
    };
    assert!(bad(5) > bad(95) * 11 / 10);
}

#[test]
fn only_the_last_game_of_a_long_match_decides_it() {
    let decides = |number, best_of| decides_all(number, BestOf::new(best_of).unwrap());
    assert_eq!(
        [1, 2, 3].map(|number| decides(number, 3)),
        [false, false, true]
    );
    assert!(!decides(1, 1));
}

#[test]
fn a_comeback_takes_longer() {
    for seed in 0..50 {
        let time = |has_come_back| {
            let mut random = ChaCha8Rng::seed_from_u64(seed);
            minutes(Chance::out_of_1000(500), has_come_back, &mut random)
        };
        assert_eq!(time(true), time(false) + 4);
    }
}

#[test]
fn a_lead_can_be_at_any_time_that_fits() {
    let games = teams(70, 70).play(2000, 1, 500, &[true]);
    let games = || games.iter().flatten();
    assert!(games().any(|game| game.teams.0.lead.unwrap().minute * 10 < game.minutes * 8));
    let others = || games().filter_map(|game| Some((game.teams.1.lead?.minute, game.minutes)));
    assert!(others().all(|(minute, minutes)| minute >= minutes / 4));
    assert!(others().any(|(minute, minutes)| minute * 10 < minutes * 3));
}

#[test]
fn a_favourite_gets_more_of_the_kills() {
    let share = |chance| {
        let games = teams(70, 70).play(2000, 1, chance, &[true]);
        let games = || games.iter().flatten();
        let won: u32 = games().map(|game| game.teams.0.kills()).sum();
        won * 1000 / games().map(GameRecord::kills).sum::<u32>()
    };
    assert!(share(950) > share(500) + 20);
}
