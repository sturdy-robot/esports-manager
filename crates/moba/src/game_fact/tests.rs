// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{BadFact, Fact, Gap, Listed, Mark, Party, PlayerId, Theme};

use super::{Figure, GameFact, Games};
use crate::{Attempt, BadCall, GameRecord, Lead, PlayerRecord, TeamRecord};

fn id(name: &str) -> PlayerId {
    format!("player:{name}").parse().unwrap()
}

fn line(name: &str, (kills, deaths, assists): (u32, u32, u32), mark: Mark) -> PlayerRecord {
    PlayerRecord {
        player: id(name),
        kills,
        deaths,
        assists,
        multi_kill: None,
        mark,
    }
}

const fn team(players: Vec<PlayerRecord>) -> TeamRecord {
    TeamRecord {
        lead: None,
        players,
    }
}

/// A game of half an hour that the first team won. Ana plays for it, and Bia for
/// the other one.
fn game() -> GameRecord {
    GameRecord {
        minutes: 30,
        has_first_won: true,
        teams: (
            team(vec![line("ana", (9, 0, 3), Mark::Excellent)]),
            team(vec![line("bia", (4, 9, 1), Mark::Bad)]),
        ),
        bad_call: None,
    }
}

const fn games(records: &[GameRecord]) -> Games<'_> {
    Games {
        records,
        has_first_won: true,
    }
}

fn named(name: &str) -> GameFact {
    let plain = GameFact::named(name, None);
    plain.or_else(|_| GameFact::named(name, Some(30))).unwrap()
}

/// The facts that are true about the games, or about a player.
fn facts(records: &[GameRecord], player: Option<&str>) -> Vec<&'static str> {
    let player = player.map(id);
    let all = GameFact::ALL.iter().map(|(name, _)| *name);
    all.filter(|name| {
        let fact = named(name);
        let is_about_player = fact.theme() == Theme::Player;
        is_about_player == player.is_some() && games(records).has(fact, player.as_ref())
    })
    .collect()
}

const NOTHING: [&str; 0] = [];

#[test]
fn an_ordinary_game_has_nothing_special() {
    assert_eq!(facts(&[game()], None), NOTHING);
    assert_eq!(facts(&[game()], Some("ana")), ["NeverDied"]);
    assert_eq!(facts(&[game()], Some("bia")), NOTHING);
    assert_eq!(facts(&[game()], Some("nobody")), NOTHING);
    // A fact about a player needs one.
    assert!(!games(&[game()]).has(GameFact::NeverDied, None));
    assert_eq!(facts(&[], None), NOTHING);
}

#[test]
fn a_player_can_kill_many_in_a_row() {
    let with = |multi_kill| {
        let mut one = game();
        one.teams.1.players[0].multi_kill = multi_kill;
        facts(&[game(), one], Some("bia"))
    };
    assert_eq!(with(Some(5)), ["Pentakill"]);
    assert_eq!(with(Some(4)), ["QuadraKill"]);
    assert_eq!(with(Some(3)), NOTHING);
}

#[test]
fn many_deaths_are_those_of_one_game() {
    let often = |least| GameFact::named("DiedOften", Some(least)).unwrap();
    let all = [game(), game()];
    let bia = id("bia");
    assert!(games(&all).has(often(9), Some(&bia)));
    assert!(!games(&all).has(often(10), Some(&bia)));
}

#[test]
fn a_game_can_be_quick_long_bloody_or_quiet() {
    let with = |minutes, kills| {
        let mut one = game();
        one.minutes = minutes;
        one.teams.0.players[0].kills = kills;
        one.teams.1.players[0].kills = 0;
        // The other game is ordinary.
        facts(&[one, game()], None)
    };
    assert_eq!(with(29, 20), ["Quick"]);
    assert_eq!(with(30, 30), NOTHING);
    assert_eq!(with(31, 20), ["Long"]);
    assert_eq!(with(30, 31), ["Bloody"]);
    assert_eq!(with(30, 10), NOTHING);
    assert_eq!(with(30, 9), ["Quiet"]);
}

#[test]
fn one_bloody_or_quiet_game_of_several_is_enough() {
    let of = |minutes, kills| {
        let mut one = game();
        one.minutes = minutes;
        one.teams.0.players[0].kills = kills;
        one.teams.1.players[0].kills = 0;
        one
    };
    // The longer game has more kills, and only the other one is bloody.
    let bloody = [of(45, 40), of(25, 30)];
    assert!(games(&bloody).has(GameFact::Bloody, None));
    let minutes = Gap::plain("minutes");
    let told = games(&bloody).tell(minutes, &[GameFact::Bloody], None);
    assert_eq!(told, Some(Figure::Number(25)));
    let quiet = [of(20, 8), of(40, 10)];
    assert!(games(&quiet).has(GameFact::Quiet, None));
}

const BAD_CALL: BadCall = BadCall {
    minute: 27,
    attempt: Attempt::Objective,
    gold: 3100,
};

#[test]
fn a_comeback_is_in_the_last_game() {
    let mut behind = game();
    behind.teams.1.lead = Some(Lead {
        gold: 5000,
        minute: 22,
    });
    let comeback = |gold| GameFact::named("Comeback", Some(gold)).unwrap();
    let last = [game(), behind.clone()];
    assert!(games(&last).has(comeback(5000), None));
    assert!(!games(&last).has(comeback(5001), None));
    assert!(!games(&[behind, game()]).has(comeback(1), None));
}

// spec: STRY-004
#[test]
fn a_bad_call_is_the_losers() {
    let mut called = game();
    called.bad_call = Some(BAD_CALL);
    assert_eq!(facts(&[called.clone(), game()], None), ["BadCall"]);
    // The winner of the match lost this game by its own mistake.
    called.has_first_won = false;
    assert_eq!(facts(&[called, game(), game()], None), NOTHING);
}

/// A game with these marks for the three players of the losing team.
fn marks<const N: usize>(has_first_won: bool, marks: [Mark; N]) -> GameRecord {
    let mut one = game();
    one.has_first_won = has_first_won;
    let players = ["x", "y", "z", "w"].into_iter().zip(marks);
    one.teams.1.players = players
        .map(|(name, mark)| line(name, (4, 1, 1), mark))
        .collect();
    one
}

#[test]
fn a_team_tilts_when_most_of_it_gets_worse() {
    use Mark::{Awesome, Bad, Good, Terrible};
    let won = marks(false, [Awesome, Awesome, Good]);
    let lost = marks(true, [Good, Good, Good]);
    let lost_again = marks(true, [Bad, Terrible, Good]);
    let tilts = |all: &[GameRecord]| games(all).has(GameFact::Tilt, None);
    assert!(tilts(&[won.clone(), lost.clone(), lost_again.clone()]));
    // One of three isn't most of them.
    let half = marks(true, [Bad, Good, Good]);
    assert!(!tilts(&[won.clone(), lost.clone(), half]));
    // Neither is two of four.
    let four = [
        marks(false, [Awesome, Awesome, Good, Good]),
        marks(true, [Good; 4]),
        marks(true, [Bad, Bad, Good, Good]),
    ];
    assert!(!tilts(&four));
    // It won the first game and led again, and then it fell.
    let led_again = [&won, &lost_again, &won, &lost, &lost_again].map(Clone::clone);
    assert!(tilts(&led_again));
    // It was never ahead, or it didn't start well.
    let level = [&lost, &won, &lost, &lost_again].map(Clone::clone);
    assert!(!tilts(&level));
    let late = [&lost, &won, &won, &lost, &lost_again].map(Clone::clone);
    assert!(!tilts(&late));
    // In a best of seven, it can be level again after its last win.
    let level_again = [&won, &lost, &lost, &won, &lost, &lost_again].map(Clone::clone);
    assert!(!tilts(&level_again));
    let three_won = [&won, &lost, &won, &lost, &won, &lost, &lost_again].map(Clone::clone);
    assert!(tilts(&three_won));
    // It never won, or the match was too short.
    assert!(!tilts(&[lost, lost_again.clone()]));
    assert!(!tilts(&[won, lost_again]));
}

#[test]
fn a_text_can_name_the_numbers() {
    let mut special = game();
    special.minutes = 48;
    special.bad_call = Some(BAD_CALL);
    special.teams.1.lead = Some(Lead {
        gold: 6200,
        minute: 31,
    });
    let all = [game(), special];
    let tell = |name: &'static str, facts: &[GameFact], player: Option<&str>| {
        games(&all).tell(Gap::plain(name), facts, player.map(id).as_ref())
    };
    let bia = Some("bia");
    assert_eq!(tell("kda", &[], bia), Some(Figure::Kda(8, 18, 2)));
    assert_eq!(tell("kills", &[], bia), Some(Figure::Number(8)));
    assert_eq!(tell("deaths", &[], bia), Some(Figure::Number(9)));
    assert_eq!(tell("assists", &[], bia), Some(Figure::Number(2)));
    assert_eq!(tell("kda", &[], None), None);
    let comeback = [GameFact::Comeback(5000)];
    assert_eq!(tell("gold", &comeback, None), Some(Figure::Number(6200)));
    assert_eq!(tell("minute", &comeback, None), Some(Figure::Number(31)));
    let call = [GameFact::BadCall];
    assert_eq!(tell("gold", &call, None), Some(Figure::Number(3100)));
    assert_eq!(tell("minute", &call, None), Some(Figure::Number(27)));
    let long = [GameFact::BadCall, named("Long")];
    assert_eq!(tell("minutes", &long, None), Some(Figure::Number(48)));
    assert_eq!(tell("total_kills", &long, None), Some(Figure::Number(13)));
    assert_eq!(tell("minutes", &[GameFact::Bloody], None), None);
    assert_eq!(tell("weather", &long, bia), None);
}

#[test]
fn everyone_who_played_is_listed() {
    let all = [game()];
    let players = games(&all).players();
    let names = players
        .iter()
        .map(|(sum, won)| (sum.player.to_string(), *won));
    let expected = [
        ("player:ana".to_owned(), true),
        ("player:bia".to_owned(), false),
    ];
    assert_eq!(names.collect::<Vec<_>>(), expected);
}

#[test]
fn a_fact_has_a_name_in_files() {
    for (name, _) in GameFact::ALL {
        let number = match GameFact::named(name, None) {
            Ok(_) => None,
            Err(BadFact::Count | BadFact::Amount) => Some(30),
            Err(other) => panic!("{name}: {other:?}"),
        };
        let fact = named(name);
        assert_eq!((fact.name(), fact.number()), (*name, number));
        // A text about a player can name them.
        let is_about_player = fact.theme() == Theme::Player;
        assert_eq!(
            fact.gaps().contains(&Gap::PLAYER),
            is_about_player,
            "{name}"
        );
        let is_loser = matches!(fact, GameFact::BadCall | GameFact::Tilt);
        assert_eq!(fact.party() == Party::Loser, is_loser, "{name}");
    }
    assert_eq!(named("Long").gaps().len(), 2);
    assert_eq!(named("BadCall").gaps().len(), 2);
    assert!(GameFact::Pentakill.excludes(&GameFact::QuadraKill));
    assert!(GameFact::NeverDied.excludes(&named("DiedOften")));
    assert!(!GameFact::Bloody.excludes(&GameFact::Pentakill));
}
