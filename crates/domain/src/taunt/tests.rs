// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;

use jiff::ToSpan;
use jiff::civil::Date;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use super::{
    History, Meeting, Reaction, Rivalry, Stand, answers_taunt, someone_taunts, taunt_weight,
};
use crate::variation::tests::range;
use crate::{Morale, Personality, Trait};

fn random() -> ChaCha8Rng {
    ChaCha8Rng::seed_from_u64(7)
}

fn someone(ambition: i64, temper: i64, ego: i64) -> Personality {
    let [ambition, temper, ego, other] =
        [ambition, temper, ego, 50].map(|value| Trait::new(value).unwrap());
    Personality {
        ambition,
        loyalty: other,
        temper,
        work_ethic: other,
        ego,
        sociability: other,
    }
}

fn day(text: &str) -> Date {
    text.parse().unwrap()
}

/// How many times someone is provoked in a hundred weeks with matches on these
/// weekdays, from Monday.
fn in_a_hundred_weeks(weekdays: &[i32], is_bracket: bool) -> usize {
    let monday = day("2027-02-01");
    let days = |days: i32| monday.saturating_add(days.days());
    let weeks = -1..=100;
    let dates: BTreeSet<Date> = weeks
        .flat_map(|week| weekdays.iter().map(move |weekday| days(week * 7 + weekday)))
        .collect();
    let mut random = random();
    (0..700)
        .filter(|today| someone_taunts(&dates, days(*today), is_bracket, &mut random))
        .count()
}

// spec: PRES-009
#[test]
fn a_league_has_about_one_a_week_in_any_calendar() {
    for weekdays in [&[5, 6][..], &[5], &[0, 2, 4, 6], &[0, 1, 2, 3, 4, 5, 6]] {
        let count = in_a_hundred_weeks(weekdays, false);
        assert!((80..=120).contains(&count), "{weekdays:?}: {count}");
        // In a real league, a few of these evenings have nobody who may do it.
        let count = in_a_hundred_weeks(weekdays, true);
        assert!((170..=250).contains(&count), "{weekdays:?}: {count}");
    }
}

#[test]
fn the_evening_after_the_last_match_counts_half() {
    let dates = BTreeSet::from([day("2027-02-10")]);
    let count = |today: &str| {
        let mut random = random();
        let all = (0..7000).filter(|_| someone_taunts(&dates, day(today), false, &mut random));
        all.count()
    };
    // Three evenings before the match, and half a one after it.
    for today in ["2027-02-07", "2027-02-10"] {
        assert!(
            (1900..2100).contains(&count(today)),
            "{today}: {}",
            count(today)
        );
    }
}

#[test]
fn nobody_is_provoked_without_a_match_today_or_in_the_next_three_days() {
    let dates = BTreeSet::from([day("2027-02-10")]);
    let mut random = random();
    let mut ever =
        |today: &str| (0..200).any(|_| someone_taunts(&dates, day(today), true, &mut random));
    assert!(!ever("2027-02-06"));
    assert!(ever("2027-02-07"));
    assert!(ever("2027-02-09"));
    // Someone who has just won can do it.
    assert!(ever("2027-02-10"));
    assert!(!ever("2027-02-11"));
}

// spec: PRES-008
#[test]
fn someone_proud_and_hot_headed_does_it_far_more_often() {
    let weight = |temper, ego| taunt_weight(&someone(50, temper, ego), Rivalry::default());
    assert!(weight(85, 85) > 100 * weight(20, 20));
    assert!(weight(85, 85) > 5 * weight(50, 50));
    // One of the two is enough to keep quiet.
    assert!(weight(50, 50) > 10 * weight(30, 50));
    assert!(weight(50, 50) > 10 * weight(50, 30));
    assert!(weight(31, 50) > 5 * weight(30, 50));
    // Almost never is not never.
    assert!(weight(30, 50) > 0);
}

#[test]
fn a_rivalry_makes_it_more_likely() {
    let player = someone(50, 50, 50);
    let weight = |rivalry| taunt_weight(&player, rivalry);
    let none = Rivalry::default();
    let close = Rivalry {
        is_close: true,
        ..none
    };
    let lost = Rivalry {
        has_lost_last: true,
        ..none
    };
    let wins = Rivalry {
        always_wins: true,
        ..none
    };
    let all = [close, lost, wins].map(weight);
    assert_eq!(all, [2, 2, 3].map(|times| times * weight(none)));
    let both = Rivalry {
        always_wins: true,
        ..close
    };
    assert_eq!(weight(both), 6 * weight(none));
}

#[test]
fn someone_proud_or_hot_headed_answers_more_often() {
    let mut random = random();
    let mut count = |temper, ego| {
        let player = someone(50, temper, ego);
        (0..1000)
            .filter(|_| answers_taunt(&player, &mut random))
            .count()
    };
    let near = |count: usize, expected: usize| count.abs_diff(expected) < 50;
    assert!(near(count(50, 80), 700) && near(count(80, 50), 700));
    assert!(near(count(50, 50), 400));
    assert!(near(count(50, 20), 200) && near(count(20, 50), 200));
    // Someone calm who thinks highly of themselves still answers.
    assert!(near(count(20, 80), 700));
}

#[test]
fn a_reaction_depends_on_personality() {
    let mut random = random();
    let mut all = |player: Personality| {
        let tries = 0..600;
        let all = tries.map(|_| Reaction::draw(&player, &mut random));
        let all: Vec<Reaction> = all.collect();
        Reaction::ALL.map(|one| all.iter().filter(|other| **other == one).count())
    };
    assert_eq!(all(someone(80, 50, 50)), [600, 0, 0]);
    assert_eq!(all(someone(50, 80, 50)), [600, 0, 0]);
    assert_eq!(all(someone(50, 20, 50)), [0, 600, 0]);
    // Someone calm can still be ambitious.
    assert_eq!(all(someone(80, 20, 50)), [600, 0, 0]);
    let others = all(someone(50, 50, 50));
    assert!(
        others.iter().all(|count| count.abs_diff(200) < 50),
        "{others:?}"
    );
}

#[test]
fn only_someone_hurt_loses_morale() {
    let after =
        |reaction: Reaction| range(|random| u8::from(reaction.morale(Morale::OKAY, random)));
    assert_eq!(after(Reaction::Motivated), (50, 50));
    assert_eq!(after(Reaction::Unmoved), (50, 50));
    assert_eq!(after(Reaction::Hurt), (45, 47));
}

// spec: PRES-013
#[test]
fn a_player_likes_support_more_than_criticism() {
    let after = |stand: Stand| range(|random| u8::from(stand.morale(Morale::OKAY, random)));
    assert_eq!(Stand::ALL.map(after), [(53, 55), (47, 49)]);
}

/// Matches from the newest: `W` won, `L` lost, and a small letter for a final.
fn history(matches: &str) -> History {
    let meeting = |one: char| Meeting {
        has_won: one.eq_ignore_ascii_case(&'w'),
        is_final: one.is_lowercase(),
    };
    History::new(&matches.chars().map(meeting).collect::<Vec<_>>())
}

// spec: PRES-010
#[test]
fn a_run_counts_from_three_wins_or_two_finals() {
    let runs = ["WWW", "ww", "wW", "WwL", "wLw", "wwLLL", "LwLw"];
    assert!(runs.iter().all(|one| history(one).always_wins()));
    let others = ["", "WW", "W", "w", "WWLW", "LWWW", "lww", "wl", "Lw"];
    assert!(!others.iter().any(|one| history(one).always_wins()));
}

#[test]
fn a_history_has_the_real_numbers() {
    let numbers = |one| {
        let History {
            has_won_last,
            won,
            finals,
            ..
        } = history(one);
        (has_won_last, won, finals)
    };
    assert_eq!(numbers(""), (None, 0, 0));
    assert_eq!(numbers("WwWLW"), (Some(true), 3, 1));
    assert_eq!(numbers("LwWw"), (Some(false), 0, 2));
    assert_eq!(numbers("Wlw"), (Some(true), 1, 0));
}
