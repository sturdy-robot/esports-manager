// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use domain::{Mark, PlayerId};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use super::{Moment, Performer, choose, fight, finish, mark, multi_kill};

fn random(seed: u64) -> ChaCha8Rng {
    ChaCha8Rng::seed_from_u64(seed)
}

const fn someone(id: &PlayerId) -> Performer<'_> {
    Performer {
        id,
        today: 70,
        swing: 0,
        hunts: 10,
        helps: 1,
        kills: 0,
        deaths: 0,
        assists: 0,
        multi_kill: None,
    }
}

fn ids() -> [PlayerId; 2] {
    ["player:a", "player:b"].map(|id| id.parse().unwrap())
}

#[test]
fn a_moment_changes_how_someone_plays() {
    let change = |has_won, decides_all, mentality, is_tilted| {
        let moment = Moment {
            has_won,
            decides_all,
        };
        moment.change(mentality, is_tilted)
    };
    assert_eq!(change(true, false, 10, false), 6);
    assert_eq!(change(false, false, 10, false), -6);
    assert_eq!(change(false, false, 10, true), -20);
    assert_eq!(change(true, true, 10, false), -14);
    assert_eq!(change(true, true, 70, false), 6);
    assert_eq!(change(true, true, 90, true), -8);
}

#[test]
fn a_better_player_kills_more_and_dies_less() {
    let id = &ids()[0];
    let good = |today| Performer {
        today,
        ..someone(id)
    };
    assert_eq!(good(50).threat(), 25_000);
    assert_eq!(good(50).weakness(), 2000);
    assert_eq!(good(130).weakness(), 400);
}

#[test]
fn points_compare_with_what_is_usual() {
    let [a, b] = &ids();
    let ours = [
        Performer {
            kills: 6,
            deaths: 1,
            assists: 2,
            ..someone(a)
        },
        Performer {
            kills: 4,
            deaths: 3,
            assists: 0,
            hunts: 30,
            swing: -8,
            ..someone(b)
        },
    ];
    let theirs = [Performer {
        kills: 4,
        ..someone(a)
    }];
    // A quarter of 10 kills is usual for a, and two deaths are for both.
    let [first, second] = &ours;
    assert_eq!(first.points(&ours, &theirs, true), 50 + 21 + 6 + 6 + 7);
    assert_eq!(first.points(&ours, &theirs, false), 50 + 21 + 6 + 6 - 7);
    // b killed 4 where 7.5 are usual.
    assert_eq!(second.points(&ours, &theirs, true), 50 - 21 - 6 - 6 - 4 + 7);
    let [other] = &theirs;
    // Nobody killed them, where 10 deaths are usual.
    assert_eq!(other.points(&theirs, &ours, true), 50 + 60 + 13 + 7 + 6);
}

#[test]
fn points_become_a_mark() {
    let marks = [17, 18, 35, 36, 63, 64, 89, 90, 114, 115].map(mark);
    let expected = [
        Mark::Terrible,
        Mark::Bad,
        Mark::Bad,
        Mark::Good,
        Mark::Good,
        Mark::Awesome,
        Mark::Awesome,
        Mark::Excellent,
        Mark::Excellent,
        Mark::Perfect,
    ];
    assert_eq!(marks, expected);
}

#[test]
fn a_higher_weight_is_chosen_more_often() {
    let [a, b] = &ids();
    let mut team = [
        someone(a),
        Performer {
            hunts: 30,
            ..someone(b)
        },
    ];
    let mut random = random(1);
    let mut count = |weight: fn(&Performer<'_>) -> u32| {
        let is_second = |_: &i32| {
            let chosen = choose(&mut team, weight, &mut random);
            chosen.is_some_and(|one| one.id == b)
        };
        (0..4000).filter(is_second).count()
    };
    let times = count(|one| one.hunts);
    assert!((2900..=3100).contains(&times), "{times}");
    assert_eq!(count(|one| one.hunts - 10), 4000);
    assert!(choose(&mut team, |_| 0, &mut random).is_none());
}

#[test]
fn every_kill_is_a_death_and_can_be_an_assist() {
    let [a, b] = &ids();
    let mut ours = [someone(a), someone(b)];
    let mut theirs = [someone(a), someone(b)];
    fight(&mut ours, &mut theirs, 2000, &mut random(2));
    let sum = |team: &[Performer<'_>], number: fn(&Performer<'_>) -> u32| -> u32 {
        team.iter().map(number).sum()
    };
    assert_eq!(sum(&ours, |one| one.kills), 2000);
    assert_eq!(sum(&theirs, |one| one.deaths), 2000);
    // The other player helps with 54% of them.
    let assists = sum(&ours, |one| one.assists);
    assert!((1000..=1160).contains(&assists), "{assists}");
    fight(&mut ours, &mut [], 5, &mut random(2));
    assert_eq!(sum(&ours, |one| one.kills), 2000);
}

#[test]
fn someone_who_helps_more_gets_more_assists() {
    let [a, b] = &ids();
    let helper = Performer {
        hunts: 0,
        helps: 5,
        ..someone(b)
    };
    let mut ours = [someone(a), helper];
    fight(&mut ours, &mut [someone(a)], 2000, &mut random(2));
    // That is 70% of those of the other player.
    let most = ours[0].kills;
    assert!(
        (66..=74).contains(&(ours[1].assists * 100 / most)),
        "{most}"
    );
}

#[test]
fn a_multi_kill_needs_enough_opponents() {
    let mut random = random(3);
    let mut counts = |most| {
        let mut counts = BTreeMap::new();
        for _ in 0..20_000 {
            *counts.entry(multi_kill(most, &mut random)).or_insert(0) += 1;
        }
        counts
    };
    assert_eq!(counts(1).keys().collect::<Vec<_>>(), [&None]);
    assert_eq!(counts(2).keys().collect::<Vec<_>>(), [&None, &Some(2)]);
    let all = counts(5);
    let times = [5, 4, 3, 2].map(|size| all.get(&Some(size)).copied().unwrap_or(0));
    for (times, limits) in times
        .iter()
        .zip([80..=160, 420..=580, 1050..=1290, 7900..=8600])
    {
        assert!(limits.contains(times), "{times} {limits:?}");
    }
}

#[test]
fn nobody_kills_two_when_one_died() {
    let [a, b] = &ids();
    let killer = || Performer {
        kills: 9,
        ..someone(a)
    };
    let dead = |id| Performer {
        deaths: 1,
        ..someone(id)
    };
    let found = |others: &[Performer<'_>]| {
        let all = (0..200).map(|seed| {
            let mut team = [killer()];
            finish(&mut team, others, &mut random(seed));
            team[0].multi_kill
        });
        all.max().unwrap()
    };
    assert_eq!(found(&[dead(a), someone(b)]), None);
    assert_eq!(found(&[dead(a), dead(b)]), Some(2));
}
