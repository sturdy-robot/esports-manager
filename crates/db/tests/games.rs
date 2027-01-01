// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What happened in the games of a match.

#[cfg(test)]
mod small;
#[cfg(test)]
mod tamper;

use std::io;
use std::path::Path;

use app::{Careers, MatchId, Now, PlayedMatch, Save, Step, Timeline};
use db::{Saves, Stamp};
use domain::{BestOf, Key, Mark, Score};
use moba::{BadCall, GameRecord, Plan, PlayerRecord, TeamRecord};
use small::{coach, drawn, now, world};
use tamper::tamper;

#[expect(clippy::unnecessary_wraps, reason = "asking the system can fail")]
const fn stamp() -> io::Result<Stamp> {
    Ok(Stamp {
        career: 1,
        seed: 7,
        made: 100,
    })
}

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
    let team = |lead, players: Vec<PlayerRecord>| TeamRecord { lead, players };
    let call = BadCall {
        minute: 31,
        plan: Plan::Objective,
        gold: 6500,
    };
    vec![
        GameRecord {
            minutes: 24,
            has_first_won: true,
            teams: (team(9000, Vec::new()), team(300, Vec::new())),
            bad_call: None,
        },
        GameRecord {
            minutes: 41,
            has_first_won: false,
            teams: (
                team(
                    5200,
                    vec![
                        player("player:b", 3, Some(2), Mark::Terrible),
                        player("player:a", 0, None, Mark::Bad),
                    ],
                ),
                team(7100, vec![player("player:c", 9, Some(5), Mark::Perfect)]),
            ),
            bad_call: Some(call),
        },
    ]
}

#[cfg(test)]
fn keep(saves: &Saves, games: &[GameRecord]) {
    let mut steps = vec![Step {
        results: vec![PlayedMatch {
            id: first_match(),
            score: Score::new(BestOf::new(3).unwrap(), 2, 1).unwrap(),
            games: games.to_vec(),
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
    let read = |id: MatchId| saves.ask(|save| save.games(&id)).unwrap().unwrap();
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
fn every_plan_and_mark_comes_back() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let mut all = Vec::new();
    for plan in Plan::ALL {
        for mark in Mark::ALL {
            let mut game = games().remove(1);
            game.bad_call.as_mut().unwrap().plan = plan;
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
    assert_eq!(read.unwrap().unwrap(), all);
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
            "moba_games SET second_lead = -1",
            "moba_games SET second_lead = 0",
            "lead",
        ),
        (
            "moba_games SET call_plan = 'nap' WHERE number = 2",
            "moba_games SET call_plan = 'base' WHERE number = 2",
            "plan",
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
