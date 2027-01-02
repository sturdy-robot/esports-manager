// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{Situation, Stakes, TablePlace, TeamFact, TeamForm};
use crate::{BestOf, Chance, Count};

fn count(number: i64) -> Count {
    Count::new(number).unwrap()
}

fn at(place: usize, played: usize) -> Option<TablePlace> {
    Some(TablePlace {
        place,
        of: 8,
        played,
    })
}

fn match_of(games: i64) -> Situation {
    Situation {
        chance: Chance::out_of_1000(500),
        best_of: BestOf::new(games).unwrap(),
        lost_games: 0,
        loser_led: 0,
        winner: TeamForm::default(),
        loser: TeamForm::default(),
        winner_won_last: 0,
        loser_won_last: false,
        stakes: Stakes::default(),
    }
}

#[test]
fn a_win_without_anything_special_has_no_facts() {
    let one = match_of(1);
    for fact in [
        TeamFact::Upset,
        TeamFact::WinnerWon(count(2)),
        TeamFact::LoserLost(count(2)),
        TeamFact::LoserHadWon(count(1)),
        TeamFact::WinnerHadLost(count(1)),
        TeamFact::WinnerInTop(count(8)),
        TeamFact::LoserInTop(count(8)),
        TeamFact::WinnerInLast(count(8)),
        TeamFact::LoserInLast(count(8)),
        TeamFact::WinnerFirst,
        TeamFact::LoserLast,
        TeamFact::LoserWonLast,
        TeamFact::WinnerWonLast(count(1)),
        TeamFact::Rivals,
        TeamFact::Final,
        TeamFact::LoserOut,
        TeamFact::WinnerIn,
        TeamFact::LoserWasChampion,
        TeamFact::FirstTitle,
        TeamFact::TitleAgain,
        TeamFact::LostFinals(count(1)),
        TeamFact::Abroad,
        TeamFact::WeakerRegionWon,
        TeamFact::LoserWasBestAtHome,
        TeamFact::Sweep,
        TeamFact::LastGame,
        TeamFact::LoserLed(count(1)),
    ] {
        assert!(!one.has(fact), "{fact:?}");
    }
}

#[test]
fn an_upset_has_a_small_chance() {
    let with = |chance| Situation {
        chance: Chance::out_of_1000(chance),
        ..match_of(1)
    };
    assert!(with(349).has(TeamFact::Upset));
    assert!(!with(350).has(TeamFact::Upset));
}

#[test]
fn runs_count_this_match_only_when_it_goes_on() {
    let mut one = match_of(1);
    one.winner.won = 2;
    one.loser.lost = 4;
    one.winner_won_last = 3;
    assert!(one.has(TeamFact::WinnerWon(count(3))) && !one.has(TeamFact::WinnerWon(count(4))));
    assert!(one.has(TeamFact::LoserLost(count(5))) && !one.has(TeamFact::LoserLost(count(6))));
    let between = |number| TeamFact::WinnerWonLast(count(number));
    assert!(one.has(between(3)) && !one.has(between(4)));
    let runs = [
        TeamFact::WinnerWon(count(2)),
        TeamFact::LoserLost(count(2)),
        between(1),
    ];
    assert_eq!(runs.map(|fact| one.run(fact)), [Some(3), Some(5), Some(4)]);

    let mut ended = match_of(1);
    ended.loser.won = 6;
    ended.winner.lost = 5;
    let had_won = |number| TeamFact::LoserHadWon(count(number));
    let had_lost = |number| TeamFact::WinnerHadLost(count(number));
    assert!(ended.has(had_won(6)) && !ended.has(had_won(7)));
    assert!(ended.has(had_lost(5)) && !ended.has(had_lost(6)));
    // It is over, so it can't be news again.
    assert_eq!(ended.run(had_won(6)), None);
}

#[test]
fn a_place_counts_after_three_matches() {
    let mut one = match_of(1);
    let top = |number| TeamFact::WinnerInTop(count(number));
    let last = |number| TeamFact::LoserInLast(count(number));
    one.winner.before = at(2, 3);
    one.loser.before = at(7, 3);
    assert!(one.has(top(2)) && !one.has(top(1)));
    assert!(one.has(last(2)) && !one.has(last(1)));
    one.winner.before = at(2, 2);
    one.loser.before = at(7, 2);
    assert!(!one.has(top(2)) && !one.has(last(2)));

    one.winner.before = at(8, 6);
    one.loser.before = at(1, 6);
    assert!(one.has(TeamFact::WinnerInLast(count(1))));
    assert!(one.has(TeamFact::LoserInTop(count(1))));
}

#[test]
fn the_table_after_the_day_has_a_leader_and_a_last_team() {
    let mut one = match_of(1);
    one.winner.now = at(1, 3);
    one.loser.now = at(8, 3);
    assert!(one.has(TeamFact::WinnerFirst) && one.has(TeamFact::LoserLast));
    one.winner.now = at(1, 2);
    one.loser.now = at(8, 2);
    assert!(!one.has(TeamFact::WinnerFirst) && !one.has(TeamFact::LoserLast));
    one.winner.now = at(2, 3);
    one.loser.now = at(7, 3);
    assert!(!one.has(TeamFact::WinnerFirst) && !one.has(TeamFact::LoserLast));
}

#[test]
fn rivals_are_next_to_each_other() {
    let with = |winner, loser| {
        let mut one = match_of(1);
        one.winner.before = winner;
        one.loser.before = loser;
        one.has(TeamFact::Rivals)
    };
    assert!(with(at(4, 3), at(5, 3)) && with(at(5, 3), at(4, 3)));
    assert!(!with(at(4, 3), at(6, 3)));
    assert!(!with(at(4, 2), at(5, 3)) && !with(at(4, 3), at(5, 2)));
}

// spec: STRY-003
#[test]
fn a_longer_match_has_a_course() {
    let with = |games, lost_games, loser_led| Situation {
        lost_games,
        loser_led,
        ..match_of(games)
    };
    assert!(with(3, 0, 0).has(TeamFact::Sweep) && !with(3, 0, 0).has(TeamFact::LastGame));
    assert!(with(5, 2, 2).has(TeamFact::LastGame) && !with(5, 1, 1).has(TeamFact::LastGame));
    assert!(!with(5, 1, 1).has(TeamFact::Sweep));
    let led = |number| TeamFact::LoserLed(count(number));
    assert!(with(5, 2, 2).has(led(2)) && !with(5, 2, 1).has(led(2)));
}

#[test]
fn a_bracket_decides_more() {
    let with = |stakes| Situation {
        stakes,
        ..match_of(1)
    };
    let has = |one: Situation| {
        [TeamFact::Final, TeamFact::LoserOut, TeamFact::WinnerIn].map(|fact| one.has(fact))
    };
    let none = Stakes::default();
    let is_final = Stakes {
        is_final: true,
        ..none
    };
    let is_loser_out = Stakes {
        is_loser_out: true,
        ..none
    };
    let is_winner_in = Stakes {
        is_winner_in: true,
        ..none
    };
    assert_eq!(has(with(is_final)), [true, false, false]);
    assert_eq!(has(with(is_loser_out)), [false, true, false]);
    assert_eq!(has(with(is_winner_in)), [false, false, true]);
}

#[test]
fn a_revenge_needs_a_defeat() {
    let mut one = match_of(1);
    one.loser_won_last = true;
    assert!(one.has(TeamFact::LoserWonLast));
}
