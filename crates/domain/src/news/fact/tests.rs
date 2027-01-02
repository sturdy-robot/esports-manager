// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::TeamFact;
use crate::news::listed::{BadFact, Fact, Listed, Party, Theme};
use crate::news::situation::{AfterLoss, AfterWin, Situation, Stakes, TablePlace, TeamForm};
use crate::news::template::Gap;
use crate::{BestOf, Chance, Count};

fn count(number: i64) -> Count {
    Count::new(number).unwrap()
}

const fn at(place: usize, played: usize) -> TablePlace {
    TablePlace {
        place,
        of: 8,
        played,
    }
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
        loser_won_last: 0,
        finals_won: 0,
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
        TeamFact::LoserHadWonAgainst(count(1)),
        TeamFact::Rivals,
        TeamFact::Final,
        TeamFact::LoserOut,
        TeamFact::WinnerIn,
        TeamFact::LoserWasChampion,
        TeamFact::FirstTitle,
        TeamFact::TitleAgain,
        TeamFact::LostFinals(count(1)),
        TeamFact::LostFinalsToWinner(count(1)),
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
    let streaks = [had_won(6), had_lost(5), TeamFact::Upset];
    assert_eq!(
        streaks.map(|fact| ended.streak(fact)),
        [Some(6), Some(5), None]
    );
    assert_eq!(one.streak(between(1)), Some(4));
}

#[test]
fn a_place_counts_after_three_matches() {
    let mut one = match_of(1);
    let top = |number| TeamFact::WinnerInTop(count(number));
    let last = |number| TeamFact::LoserInLast(count(number));
    one.winner.before = Some(at(2, 3));
    one.loser.before = Some(at(7, 3));
    assert!(one.has(top(2)) && !one.has(top(1)));
    assert!(one.has(last(2)) && !one.has(last(1)));
    one.winner.before = Some(at(2, 2));
    one.loser.before = Some(at(7, 2));
    assert!(!one.has(top(2)) && !one.has(last(2)));

    one.winner.before = Some(at(8, 6));
    one.loser.before = Some(at(1, 6));
    assert!(one.has(TeamFact::WinnerInLast(count(1))));
    assert!(one.has(TeamFact::LoserInTop(count(1))));
}

#[test]
fn the_table_after_the_day_has_a_leader_and_a_last_team() {
    let mut one = match_of(1);
    one.winner.now = Some(at(1, 3));
    one.loser.now = Some(at(8, 3));
    assert!(one.has(TeamFact::WinnerFirst) && one.has(TeamFact::LoserLast));
    one.winner.now = Some(at(1, 2));
    one.loser.now = Some(at(8, 2));
    assert!(!one.has(TeamFact::WinnerFirst) && !one.has(TeamFact::LoserLast));
    one.winner.now = Some(at(2, 3));
    one.loser.now = Some(at(7, 3));
    assert!(!one.has(TeamFact::WinnerFirst) && !one.has(TeamFact::LoserLast));
}

#[test]
fn rivals_are_next_to_each_other() {
    let with = |winner, loser| {
        let mut one = match_of(1);
        one.winner.before = Some(winner);
        one.loser.before = Some(loser);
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
    for (games, is_one) in [(1, true), (3, false), (5, false)] {
        let of = with(games, 0, 0);
        assert_eq!(of.has(TeamFact::OneGame), is_one, "{games}");
        assert_eq!(of.has(TeamFact::Series), !is_one, "{games}");
    }
    let led = |number| TeamFact::LoserLed(count(number));
    assert!(with(5, 2, 2).has(led(2)) && !with(5, 2, 1).has(led(2)));
}

// spec: STRY-009
#[test]
fn a_bracket_decides_more() {
    let has = |winner, loser| {
        let one = Situation {
            stakes: Stakes { winner, loser },
            ..match_of(1)
        };
        let all = [
            TeamFact::Final,
            TeamFact::WinnerIn,
            TeamFact::WinnerPlaysOn,
            TeamFact::WinnerWaits,
            TeamFact::LoserLastChance,
            TeamFact::LoserOut,
        ];
        all.map(|fact| u8::from(one.has(fact)))
    };
    let lost = AfterLoss::Nothing;
    assert_eq!(has(AfterWin::Nothing, lost), [0, 0, 0, 0, 0, 0]);
    assert_eq!(has(AfterWin::Title, lost), [1, 0, 0, 0, 0, 0]);
    assert_eq!(has(AfterWin::LaterStage, lost), [0, 1, 0, 0, 0, 0]);
    let next = |is_known| AfterWin::NextMatch { is_known };
    assert_eq!(has(next(true), AfterLoss::LastChance), [0, 0, 1, 0, 1, 0]);
    assert_eq!(has(next(false), AfterLoss::Out), [0, 0, 1, 1, 0, 1]);
}

#[test]
fn a_revenge_needs_a_defeat() {
    let mut one = match_of(1);
    one.loser_won_last = 1;
    assert!(one.has(TeamFact::LoserWonLast));
}

// spec: PRES-011
#[test]
fn a_long_run_against_one_team_can_end() {
    let one = Situation {
        loser_won_last: 4,
        ..match_of(1)
    };
    let against = |number| TeamFact::LoserHadWonAgainst(count(number));
    assert!(one.has(against(4)) && !one.has(against(5)));
    assert_eq!(
        (one.streak(against(3)), one.run(against(3))),
        (Some(4), None)
    );
    assert!(against(3).excludes(&TeamFact::WinnerWonLast(count(1))));
}

// spec: STRY-010
#[test]
fn a_team_can_lose_every_final_to_the_same_one() {
    let with = |winner| Situation {
        finals_won: 2,
        stakes: Stakes {
            winner,
            loser: AfterLoss::Out,
        },
        ..match_of(5)
    };
    let lost = |number| TeamFact::LostFinalsToWinner(count(number));
    let decider = with(AfterWin::Title);
    assert!(decider.has(lost(3)) && !decider.has(lost(4)));
    assert_eq!(
        (decider.streak(lost(3)), decider.run(lost(3))),
        (Some(3), None)
    );
    // Another match between the two isn't a final.
    assert!(!with(AfterWin::LaterStage).has(lost(3)));
}

// spec: PKGE-038
#[test]
fn a_fact_has_a_name_in_files() {
    for (name, _) in TeamFact::ALL {
        let plain = TeamFact::named(name, None);
        let counted = TeamFact::named(name, Some(4));
        let (fact, number) = match (plain, counted) {
            (Ok(fact), Err(BadFact::NoNumber)) => (fact, None),
            (Err(BadFact::Count), Ok(fact)) => (fact, Some(4)),
            other => panic!("{name}: {other:?}"),
        };
        assert_eq!((fact.name(), fact.number()), (*name, number));
    }
    let won = |number| TeamFact::named("WinnerWon", Some(number));
    assert_eq!([won(0), won(65)], [Err(BadFact::Count); 2]);
    assert_eq!(TeamFact::named("Winner", None), Err(BadFact::Unknown));
}

#[test]
fn a_fact_knows_what_it_is_about() {
    let about = |name| {
        let fact = TeamFact::named(name, None).or_else(|_| TeamFact::named(name, Some(2)));
        let fact = fact.unwrap();
        assert!(!fact.is_about_words(), "{name}");
        assert!(!fact.is_after_win(), "{name}");
        (fact.theme(), fact.party(), fact.gaps() == [Gap::STREAK])
    };
    let (the_match, table) = (Theme::Match, Theme::Table);
    for name in ["Upset", "Sweep", "Final", "WinnerIn", "LoserWonLast"] {
        assert_eq!(about(name), (the_match, Party::Winner, false), "{name}");
    }
    for name in ["LoserOut", "LoserLed", "LostFinals", "LoserWasChampion"] {
        assert_eq!(about(name), (the_match, Party::Loser, false), "{name}");
    }
    for name in [
        "WinnerWon",
        "WinnerHadLost",
        "WinnerWonLast",
        "LoserHadWonAgainst",
    ] {
        assert_eq!(about(name), (the_match, Party::Winner, true), "{name}");
    }
    for name in ["LoserLost", "LoserHadWon", "LostFinalsToWinner"] {
        assert_eq!(about(name), (the_match, Party::Loser, true), "{name}");
    }
    for name in ["WinnerInTop", "WinnerInLast", "WinnerFirst", "Rivals"] {
        assert_eq!(about(name), (table, Party::Winner, false), "{name}");
    }
    for name in ["LoserInTop", "LoserInLast", "LoserLast"] {
        assert_eq!(about(name), (table, Party::Loser, false), "{name}");
    }
}
