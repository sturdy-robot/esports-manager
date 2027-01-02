// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What happened in the games of a match.

#[cfg(test)]
mod small;
#[cfg(test)]
mod stamp;
#[cfg(test)]
mod tamper;

use std::path::Path;

use app::{Careers, GameRecords, GenreContent, MatchId, Now, PlayedMatch, Save, Step, Timeline};
use db::Saves;
use domain::{BestOf, Key, Mark, Score};
use moba::{Attempt, BadCall, GameRecord, Lead, PlayerRecord, TeamRecord};
use small::{coach, drawn, now, world};
use stamp::stamp;
use tamper::tamper;

#[cfg(test)]
fn career(folder: &Path) -> Saves {
    let saves = Saves::resume(folder.to_owned(), stamp);
    let today = "2027-01-16".parse().unwrap();
    let now = Now { today, ..now() };
    saves.begin(&world(), &coach(), &drawn(), &now).unwrap();
    saves
}

#[cfg(test)]
fn first_match() -> MatchId {
    MatchId {
        tournament: "tournament:league".parse().unwrap(),
        split: Key::new("winter").unwrap(),
        stage: Key::new("regular").unwrap(),
        season: 1,
        number: 1,
    }
}

#[cfg(test)]
fn player(id: &str, kills: u32, multi_kill: Option<u32>, mark: Mark) -> PlayerRecord {
    PlayerRecord {
        player: id.parse().unwrap(),
        kills,
        deaths: 2,
        assists: 7,
        multi_kill,
        mark,
    }
}

#[cfg(test)]
/// Two games. The second has everything that a game can have.
fn games() -> Vec<GameRecord> {
    let team = |lead: Option<(u32, u32)>, players: Vec<PlayerRecord>| TeamRecord {
        lead: lead.map(|(gold, minute)| Lead { gold, minute }),
        players,
    };
    let call = BadCall {
        minute: 31,
        attempt: Attempt::Objective,
        gold: 6500,
    };
    vec![
        GameRecord {
            minutes: 24,
            has_first_won: true,
            teams: (team(Some((9000, 23)), Vec::new()), team(None, Vec::new())),
            bad_call: None,
        },
        GameRecord {
            minutes: 41,
            has_first_won: false,
            teams: (
                team(
                    Some((5200, 29)),
                    vec![
                        player("player:b", 3, Some(2), Mark::Terrible),
                        player("player:a", 0, None, Mark::Bad),
                    ],
                ),
                team(
                    Some((7100, 40)),
                    vec![player("player:c", 9, Some(5), Mark::Perfect)],
                ),
            ),
            bad_call: Some(call),
        },
    ]
}

#[cfg(test)]
fn keep(saves: &Saves, games: &[GameRecord]) {
    keep_at(saves, first_match(), games);
}

#[cfg(test)]
fn keep_at(saves: &Saves, id: MatchId, games: &[GameRecord]) {
    let mut steps = vec![Step {
        results: vec![PlayedMatch {
            id,
            score: Score::new(BestOf::new(3).unwrap(), 2, 1).unwrap(),
            games: GameRecords::Moba(games.to_vec()),
        }],
        ..Step::on("2027-01-16".parse().unwrap())
    }];
    saves.advance(&mut |_| Ok(steps.pop())).unwrap();
}

// spec: MTCH-011
#[test]
fn a_save_keeps_what_happened_in_each_game() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let read = |id: MatchId| {
        let GameRecords::Moba(games) = saves.ask(|save| save.games(&id)).unwrap().unwrap();
        games
    };
    assert_eq!(read(first_match()), []);
    keep(&saves, &games());
    assert_eq!(read(first_match()), games());
    // Another match has the same number, and nobody has played it.
    let others = [
        MatchId {
            tournament: "tournament:event".parse().unwrap(),
            ..first_match()
        },
        MatchId {
            season: 2,
            ..first_match()
        },
        MatchId {
            number: 2,
            ..first_match()
        },
    ];
    assert!(others.into_iter().all(|id| read(id).is_empty()));
}

#[test]
fn a_season_has_the_games_of_each_match() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let read = |tournament: &str, season| {
        let tournament = tournament.parse().unwrap();
        let games = saves.ask(|save| save.season_games(&tournament, season));
        games.unwrap().unwrap()
    };
    assert_eq!(read("tournament:league", 1), []);
    let second = MatchId {
        number: 2,
        ..first_match()
    };
    // The later match was written first.
    keep_at(&saves, second, &games()[1..]);
    keep(&saves, &games());
    let expected = [games(), games()[1..].to_vec()].map(GameRecords::Moba);
    assert_eq!(read("tournament:league", 1), expected);
    assert_eq!(read("tournament:league", 2), []);
    assert_eq!(read("tournament:event", 1), []);
}

#[test]
fn a_player_has_every_match_they_took_part_in() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let of = |id: &str| {
        let all = saves.ask(|save| save.matches_of(&id.parse().unwrap()));
        let all = all.unwrap().unwrap().into_iter();
        all.map(|(id, game, score)| (id.number, game.date.to_string(), score.games()))
            .collect::<Vec<_>>()
    };
    assert_eq!(of("player:a"), []);
    let second = MatchId {
        number: 2,
        ..first_match()
    };
    keep_at(&saves, second, &games());
    // Only the later match had a game with this player.
    keep(&saves, &games()[..1]);
    let days = saves.ask(|save| save.last_results(&"team:us".parse().unwrap(), 9));
    let day = days.unwrap().unwrap()[0].0.date.to_string();
    assert_eq!(of("player:a"), [(2, day, (2, 1))]);
}

#[test]
fn one_player_is_the_same_as_in_their_team() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let GenreContent::Moba(world) = world().genre;
    for (id, player) in &world.players {
        let read = saves.ask(|save| save.find_player(id)).unwrap().unwrap();
        let GenreContent::Moba(content) = read.unwrap();
        assert_eq!(content.roles, world.roles);
        assert_eq!(content.players, [(id.clone(), player.clone())].into());
    }
    let nobody = saves.ask(|save| save.find_player(&"player:nobody".parse().unwrap()));
    assert_eq!(nobody, Ok(Some(None)));
}

#[test]
fn every_plan_and_mark_comes_back() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let mut all = Vec::new();
    for attempt in Attempt::ALL {
        for mark in Mark::ALL {
            let mut game = games().remove(1);
            game.bad_call.as_mut().unwrap().attempt = attempt;
            game.teams
                .0
                .players
                .iter_mut()
                .for_each(|one| one.mark = mark);
            all.push(game);
        }
    }
    keep(&saves, &all);
    let read = saves.ask(|save| save.games(&first_match()));
    assert_eq!(read.unwrap().unwrap(), GameRecords::Moba(all));
}

#[test]
fn a_damaged_game_is_named() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    keep(&saves, &games());
    let file = home.path().join("0000000000000001-101.sqlite");
    for (change, back, wrong) in [
        (
            "moba_games SET minutes = -1",
            "moba_games SET minutes = 30",
            "minutes",
        ),
        (
            "moba_games SET second_lead = -1 WHERE number = 2",
            "moba_games SET second_lead = 0 WHERE number = 2",
            "lead",
        ),
        (
            "moba_games SET call_attempt = 'nap' WHERE number = 2",
            "moba_games SET call_attempt = 'base' WHERE number = 2",
            "attempt",
        ),
        (
            "moba_game_players SET deaths = -1",
            "moba_game_players SET deaths = 1",
            "deaths",
        ),
        (
            "moba_game_players SET multi_kill = -1",
            "moba_game_players SET multi_kill = NULL",
            "multi kill",
        ),
        (
            "moba_game_players SET mark = 'fine'",
            "moba_game_players SET mark = 'good'",
            "mark",
        ),
        (
            "moba_game_players SET player = 'b'",
            "moba_game_players SET player = 'player:b'",
            "player",
        ),
    ] {
        tamper(&file, &format!("UPDATE {change}"));
        let problem = saves.ask(|save| save.games(&first_match())).unwrap_err();
        assert!(
            problem.detail.contains(&format!("the {wrong} of")),
            "{}",
            problem.detail
        );
        tamper(&file, &format!("UPDATE {back}"));
        assert!(saves.ask(|save| save.games(&first_match())).is_ok());
    }
}
