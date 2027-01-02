// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;

use domain::{BestOf, Effect, Line, Match, Score};

use super::{
    AfterMatch, MatchRound, MatchToday, OwnMatch, matches_today, next_match, rival_pictures,
};
use crate::save::fake::{Broken, OneTeam, broken};
use crate::test_world::played_cup::{Game, TEAMS, save};
use crate::test_world::{content, cup, event, key, knockout, league, player};
use crate::{Image, ImageFormat, KeptMatch, KeptTournament, OvrRange, RoundName, career};

/// On the day of the second match, before or after it.
const fn games(score: Option<(u8, u8)>) -> [Game<'static>; 4] {
    [
        ("2027-01-16", "team:strong", "team:weak", Some((1, 0))),
        ("2027-01-16", "team:strong", "team:us", Some((1, 0))),
        ("2027-01-23", "team:weak", "team:us", score),
        ("2027-01-30", "team:us", "team:strong", None),
    ]
}

fn on_match_day(score: Option<(u8, u8)>) -> OneTeam {
    save(cup(TEAMS), &games(score))
}

fn first_today(save: &mut OneTeam) -> MatchToday {
    matches_today(save).unwrap().remove(0)
}

fn today(score: Option<(u8, u8)>) -> MatchToday {
    first_today(&mut on_match_day(score))
}

fn sides(game: &OwnMatch) -> [(&str, Option<u32>, u32, u32); 2] {
    [&game.us, &game.them].map(|side| (&*side.team.id, side.place, side.won, side.lost))
}

// spec: MTCH-007
#[test]
fn the_match_today_is_the_next_one_until_it_is_played() {
    let next = |score| next_match(&mut on_match_day(score)).unwrap().unwrap();
    let today = next(None);
    assert_eq!(
        (&*today.day, today.round),
        ("2027-01-23", MatchRound::MatchDay { number: 2 })
    );
    assert_eq!((today.hour, today.best_of), (13, 3));
    assert_eq!(today.tournament.name, "Cup");
    assert_eq!(today.score, None);
    assert_eq!(next(Some((0, 1))).day, "2027-01-30");
}

#[test]
fn the_users_team_comes_first() {
    let game = today(Some((0, 1))).game;
    assert_eq!(game.score, Some((1, 0)));
    let expected = [("team:us", Some(2), 1, 1), ("team:weak", Some(3), 0, 2)];
    assert_eq!(sides(&game), expected);
    assert_eq!(game.us.last, [false, true]);

    let mut home = on_match_day(Some((0, 1))).on("2027-01-30");
    let game = first_today(&mut home).game;
    assert_eq!((&*game.us.team.id, game.score), ("team:us", None));
}

#[test]
fn a_result_shows_the_place_before_it() {
    let lost = today(Some((1, 0)));
    assert_eq!((lost.place_before, lost.game.us.place), (Some(2), Some(3)));
    let won = today(Some((0, 1)));
    assert_eq!((won.place_before, won.game.us.place), (Some(2), Some(2)));
}

#[test]
fn nobody_has_a_place_before_the_first_match() {
    let mut first = save(cup(TEAMS), &[("2027-01-23", "team:us", "team:weak", None)]);
    let today = first_today(&mut first);
    assert_eq!(today.place_before, None);
    assert_eq!((today.game.us.place, today.game.them.place), (None, None));
}

// spec: PLYR-003
// spec: GAME-017
#[test]
fn rivals_are_ranges_that_an_analyst_sees_closer() {
    let players = || {
        content([
            ("player:ana", player("Ana", "2006-03-14", "team:us", 80)),
            ("player:bia", player("Bia", "2006-03-14", "team:weak", 70)),
        ])
    };
    let ovr = |effects: BTreeSet<Effect>| -> OvrRange {
        let mut save = on_match_day(None).with(players());
        save.effects = effects;
        let rivals = first_today(&mut save).rivals;
        let names: Vec<_> = rivals.iter().map(|rival| &*rival.nickname).collect();
        assert_eq!(names, ["Bia"]);
        assert_eq!(rivals[0].role.name, "Mid");
        rivals[0].ovr
    };
    let usual = ovr([Effect::LessTrust].into());
    let close = ovr([Effect::CloseRivalRanges].into());
    assert_eq!((usual.most - usual.least, close.most - close.least), (4, 2));
    assert!((usual.least..=usual.most).contains(&70));
    assert!((close.least..=close.most).contains(&70));
}

#[test]
fn rivals_have_their_pictures_on_match_day() {
    let pictures = |day: &str| {
        let mut save = on_match_day(None).on(day);
        let image = Image {
            format: ImageFormat::Png,
            bytes: b"hi".to_vec(),
        };
        save.rival_pictures = [("player:bia".parse().unwrap(), image)].into();
        rival_pictures(&mut save).unwrap()
    };
    let bia = pictures("2027-01-23");
    assert_eq!(bia["player:bia"], "data:image/png;base64,aGk=");
    assert!(pictures("2027-01-24").is_empty());
}

#[test]
fn a_team_can_be_without_a_match() {
    let mut free = on_match_day(None).on("2027-01-24");
    assert_eq!(matches_today(&mut free), Ok(Vec::new()));
    let mut over = save(cup(TEAMS), &games(Some((1, 0)))[..3]);
    assert_eq!(next_match(&mut over), Ok(None));
    let mut alone = OneTeam::us(None, content([]));
    assert_eq!(next_match(&mut alone), Ok(None));
    assert_eq!(matches_today(&mut alone), Ok(Vec::new()));
}

#[test]
fn a_league_has_a_region_and_the_users_team() {
    let mut save = on_match_day(None);
    let league = save.tournaments.values().next().unwrap().clone();
    let mut event = league.clone();
    event.region = None;
    event.tournament.name = Line::new("Event").unwrap();
    let mut other = league;
    other.tournament = cup(["team:strong", "team:weak", "team:new"]);
    other.tournament.name = Line::new("Other").unwrap();
    // Both come before the cup.
    for (id, kept) in [("tournament:a", event), ("tournament:b", other)] {
        save.tournaments.insert(id.parse().unwrap(), kept);
    }
    let league = career(&mut save).unwrap().league.unwrap();
    assert_eq!(league.tournament.name, "Cup");
}

#[test]
fn a_damaged_save_has_no_matches() {
    assert_eq!(next_match(&mut Broken), Err(broken()));
    assert_eq!(matches_today(&mut Broken), Err(broken()));
    assert_eq!(rival_pictures(&mut Broken), Err(broken()));
}

/// The final of a small cup after its table, in which our team is second. The
/// results are of its two matches, and weak is third.
fn in_the_final(scores: [Option<(u8, u8)>; 2]) -> OneTeam {
    let table = [
        ("2027-01-16", "team:strong", "team:weak", Some((1, 0))),
        ("2027-01-23", "team:strong", "team:us", Some((1, 0))),
        ("2027-01-30", "team:weak", "team:us", Some((0, 1))),
    ];
    let mut save = save(knockout(TEAMS), &table);
    let best_of = BestOf::new(5).unwrap();
    let final_match = |number, day: &str, teams: [&str; 2], score: Option<(u8, u8)>| KeptMatch {
        stage: key("final"),
        number,
        game: Match {
            date: day.parse().unwrap(),
            best_of,
            teams: (teams[0].parse().unwrap(), teams[1].parse().unwrap()),
        },
        score: score.and_then(|(first, second)| Score::new(best_of, first, second)),
    };
    let [first, last] = scores;
    let matches = save.matches.get_mut(&key("one")).unwrap();
    matches.push(final_match(
        1,
        "2027-03-13",
        ["team:us", "team:weak"],
        first,
    ));
    if first.is_some_and(|(us, _)| us == 3) {
        matches.push(final_match(
            2,
            "2027-03-20",
            ["team:strong", "team:us"],
            last,
        ));
    }
    save
}

// spec: COMP-018
#[test]
fn a_match_of_a_bracket_is_the_users_next_one() {
    let round = |round| MatchRound::Bracket {
        stage: "Final".to_owned(),
        round,
    };
    let mut before = in_the_final([None, None]).on("2027-02-10");
    let game = next_match(&mut before).unwrap().unwrap();
    assert_eq!((&*game.day, game.best_of, game.hour), ("2027-03-13", 5, 13));
    assert_eq!(game.round, round(RoundName::Semifinal));
    // The places and the records are those of the table before it.
    let expected = [("team:us", Some(2), 1, 1), ("team:weak", Some(3), 0, 2)];
    assert_eq!(sides(&game), expected);
    assert_eq!(game.us.last, [false, true]);

    let mut later = in_the_final([Some((3, 1)), None]).on("2027-03-14");
    let game = next_match(&mut later).unwrap().unwrap();
    assert_eq!(game.round, round(RoundName::Final));
    assert_eq!(game.us.team.id, "team:us");
    assert_eq!(game.us.last, [false, true, true]);
    assert_eq!(
        career(&mut later)
            .unwrap()
            .league
            .unwrap()
            .bracket
            .as_deref(),
        Some("Final")
    );
}

// spec: COMP-018
#[test]
fn a_result_in_a_bracket_says_what_comes_next() {
    let after = |scores, day: &str| first_today(&mut in_the_final(scores).on(day)).after;
    assert_eq!(after([None, None], "2027-03-13"), None);
    let plays_on = AfterMatch::PlaysOn {
        round: RoundName::Final,
        day: "2027-03-20".to_owned(),
    };
    assert_eq!(after([Some((3, 0)), None], "2027-03-13"), Some(plays_on));
    assert_eq!(
        after([Some((2, 3)), None], "2027-03-13"),
        Some(AfterMatch::Out)
    );
    let last = |score| after([Some((3, 0)), Some(score)], "2027-03-20");
    assert_eq!(last((1, 3)), Some(AfterMatch::Champion));
    assert_eq!(last((3, 1)), Some(AfterMatch::Out));
    let mut out = in_the_final([Some((2, 3)), None]).on("2027-03-14");
    assert_eq!(career(&mut out).unwrap().league.unwrap().bracket, None);
}

// spec: COMP-015
#[test]
fn a_deciding_game_is_the_second_match_of_its_day() {
    let circle = [
        ("2027-01-16", "team:strong", "team:weak", Some((1, 0))),
        ("2027-01-23", "team:weak", "team:us", Some((1, 0))),
        ("2027-01-30", "team:us", "team:strong", Some((1, 0))),
        ("2027-01-30", "team:us", "team:weak", None),
    ];
    let mut save = save(league(TEAMS, 1, 1), &circle).on("2027-01-30");
    let all = matches_today(&mut save).unwrap();
    let rounds: Vec<MatchRound> = all.iter().map(|one| one.game.round.clone()).collect();
    assert_eq!(
        rounds,
        [MatchRound::MatchDay { number: 3 }, MatchRound::Deciding]
    );
    let ids: Vec<&str> = all.iter().map(|one| &*one.game.them.team.id).collect();
    assert_eq!(ids, ["team:strong", "team:weak"]);
    // The day began in third place. The first match has already changed it.
    let before: Vec<Option<u32>> = all.iter().map(|one| one.place_before).collect();
    assert_eq!(before, [Some(3), None]);
    // It is a single game, and no win or loss in the table.
    let last = &all[1].game;
    assert_eq!(
        (last.best_of, last.hour, last.us.won, last.us.lost),
        (1, 14, 1, 1)
    );
}

/// The user's team is in no table of an event, only in its final.
#[test]
fn a_match_of_an_event_is_the_users_next_one() {
    let open = event("Open", "2027-02-20", &[("cup/one/all", 1, 2)]);
    let league = &games(Some((0, 1)))[..3];
    let mut save = save(cup(TEAMS), league).on("2027-02-20");
    let one = |score: Option<(u8, u8)>| KeptMatch {
        stage: key("first"),
        number: 1,
        game: Match {
            date: "2027-02-20".parse().unwrap(),
            best_of: BestOf::new(5).unwrap(),
            teams: ("team:strong".parse().unwrap(), "team:us".parse().unwrap()),
        },
        score: score.and_then(|(one, other)| Score::new(BestOf::new(5).unwrap(), one, other)),
    };
    let kept = KeptTournament {
        tournament: open,
        region: None,
        logo: None,
    };
    save.tournaments
        .insert("tournament:open".parse().unwrap(), kept);
    save.matches.insert(key("open"), vec![one(None)]);
    let next = next_match(&mut save).unwrap().unwrap();
    assert_eq!(
        (&*next.tournament.id, &*next.day),
        ("tournament:open", "2027-02-20")
    );
    assert_eq!(
        sides(&next),
        [("team:us", None, 0, 0), ("team:strong", None, 0, 0)]
    );

    save.matches.insert(key("open"), vec![one(Some((1, 3)))]);
    let today = first_today(&mut save);
    assert_eq!(today.game.score, Some((3, 1)));
    let expected = [("team:us", None, 1, 0), ("team:strong", None, 0, 1)];
    assert_eq!(sides(&today.game), expected);
    assert_eq!(today.game.us.last, [true]);
    assert_eq!(
        (today.place_before, today.after),
        (None, Some(AfterMatch::Champion))
    );
    // Home still shows the table of the league.
    let league = career(&mut save).unwrap().league.unwrap();
    assert_eq!(league.tournament.id, "tournament:cup");
}
