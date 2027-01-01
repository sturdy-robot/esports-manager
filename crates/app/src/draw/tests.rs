// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;

use domain::{Score, TeamId, Tournament};

use super::first_draws;
use crate::save::fake::OneTeam;
use crate::test_world::career::{Career, career};
use crate::test_world::{content, cup, key, knockout, league, player, world};
use crate::{DueMatch, KeptMatch, KeptTournament, Step, World, go_on, play_match};

const TEAMS: [&str; 3] = ["team:empty", "team:strong", "team:weak"];

fn with(ids: &[&str]) -> World {
    let tournaments = ids
        .iter()
        .map(|id| (id.parse().unwrap(), cup(TEAMS)))
        .collect();
    World {
        tournaments,
        ..world()
    }
}

// spec: COMP-013
#[test]
fn only_the_first_stage_is_known_from_the_start() {
    let draws = first_draws(&with(&["tournament:cup"]), 7);
    let all = draws.iter().map(|one| one.id.to_string());
    let expected = [1, 2, 3].map(|number| format!("tournament:cup/one/all/1/{number}"));
    assert_eq!(all.collect::<Vec<_>>(), expected);
}

fn games(draws: &[DueMatch]) -> Vec<&domain::Match> {
    draws.iter().map(|one| &one.game).collect()
}

// spec: COMP-012
#[test]
fn the_same_save_always_has_the_same_draw() {
    let cup = first_draws(&with(&["tournament:cup"]), 7);
    assert_eq!(first_draws(&with(&["tournament:cup"]), 7), cup);
    let more = first_draws(&with(&["tournament:a_mod", "tournament:cup"]), 7);
    assert_eq!(more[3..], cup);
}

// spec: COMP-012
#[test]
fn every_save_and_every_stage_has_its_own_draw() {
    let world = with(&["tournament:cup", "tournament:other"]);
    let orders: BTreeSet<String> = (0..100)
        .map(|seed| format!("{:?}", games(&first_draws(&world, seed)[..3])))
        .collect();
    // Three teams have six orders.
    assert_eq!(orders.len(), 6);
    let together = (0..20).filter(|seed| {
        let draws = first_draws(&world, *seed);
        games(&draws[..3]) == games(&draws[3..])
    });
    assert!(together.count() < 15);
}

/// A career with a tournament of its own, in which the teams are as good as
/// each other.
fn season(tournament: Tournament, seed: u64) -> Career {
    let career = career(&[]);
    {
        let mut save = career.save.borrow_mut();
        let id = "tournament:cup".parse().unwrap();
        let world = World {
            tournaments: [(id, tournament.clone())].into(),
            ..world()
        };
        let (ana, bia, caio) = ("player:ana", "player:bia", "player:caio");
        let equal = |id, team| (id, player("Ana", "2006-03-14", team, 75));
        save.content = content([
            equal(ana, "team:us"),
            equal(bia, "team:weak"),
            equal(caio, "team:strong"),
        ]);
        save.seed = seed;
        save.now.today = "2027-01-14".parse().unwrap();
        save.due = first_draws(&world, seed);
        let known = save.due.iter().map(|one| KeptMatch {
            stage: one.id.stage.clone(),
            number: one.id.number,
            game: one.game.clone(),
            score: None,
        });
        save.matches = [(key("one"), known.collect())].into();
        let kept = KeptTournament {
            tournament,
            region: None,
            logo: None,
        };
        save.tournaments = [("tournament:cup".parse().unwrap(), kept)].into();
    }
    Career {
        space: 1000,
        ..career
    }
}

/// Plays until this day.
fn play_until(career: &Career, day: &str) {
    // The user doesn't answer anyone.
    let left: Vec<u32> = (1..200).collect();
    for _ in 0..400 {
        if career.today().as_str() >= day {
            return;
        }
        go_on(career, &left).unwrap();
        play_match(career).unwrap();
    }
    panic!("it stopped on {}", career.today());
}

fn stage(save: &OneTeam, split: &str, stage: &str) -> Vec<KeptMatch> {
    let all = save.matches.get(&key(split)).into_iter().flatten();
    all.filter(|one| one.stage == key(stage)).cloned().collect()
}

fn winner(one: &KeptMatch) -> TeamId {
    let (first, second) = one.game.teams.clone();
    let (won, lost) = one.score.map(Score::games).unwrap();
    if won > lost { first } else { second }
}

const US: [&str; 3] = ["team:us", "team:strong", "team:weak"];

// spec: COMP-016
#[test]
fn every_stage_of_every_split_is_played() {
    for seed in 0..12 {
        let career = season(cup(US), seed);
        play_until(&career, "2027-10-01");
        let save = career.save.borrow();
        for split in ["one", "two"] {
            let (all, best) = (stage(&save, split, "all"), stage(&save, split, "best"));
            let last = stage(&save, split, "final");
            assert!(
                all.len() >= 3 && !best.is_empty() && last.len() == 1,
                "{seed}"
            );
            let over = |one: &KeptMatch| one.score.is_some();
            assert!(all.iter().chain(&best).chain(&last).all(over), "{seed}");
            // The two best teams of the first stage meet in the second, and in the final.
            let pair = |one: &KeptMatch| {
                let mut pair = [one.game.teams.0.clone(), one.game.teams.1.clone()];
                pair.sort();
                pair
            };
            assert_eq!(pair(&best[0]), pair(&last[0]));
        }
        assert!(save.due.is_empty(), "{seed}");
    }
}

/// The days on which these matches became known, and how many at a time.
fn known(career: &Career, split: &str, stage: &str) -> Vec<(String, usize)> {
    let steps = career.steps.borrow();
    let count = |step: &Step| {
        let new = step.new_matches.iter();
        new.filter(|one| one.id.split == key(split) && one.id.stage == key(stage))
            .count()
    };
    let days = steps
        .iter()
        .map(|step| (step.today.to_string(), count(step)));
    days.filter(|(_, count)| *count > 0).collect()
}

// spec: COMP-013
#[test]
fn a_calendar_comes_out_when_the_split_before_it_ends() {
    let career = season(cup(US), 3);
    play_until(&career, "2027-04-01");
    let (the_final, morning) = ("2027-03-20", "2027-03-21");
    let [(out, count)] = &known(&career, "two", "all")[..] else {
        panic!("it came out more than once");
    };
    // The user's own final ends in the middle of the day.
    assert!([the_final, morning].contains(&out.as_str()), "{out}");
    assert_eq!(*count, 3);
}

// spec: COMP-016
#[test]
fn a_bracket_gives_each_match_its_teams() {
    for seed in 0..12 {
        let career = season(knockout(US), seed);
        play_until(&career, "2027-04-01");
        let save = career.save.borrow();
        let all = stage(&save, "one", "final");
        assert_eq!(all.len(), 2, "{seed}");
        assert_eq!((all[0].number, all[1].number), (1, 2));
        assert_eq!(all[1].game.teams.1, winner(&all[0]));
        // The best team of the table waited.
        let waited = &all[1].game.teams.0;
        assert!(![&all[0].game.teams.0, &all[0].game.teams.1].contains(&waited));
        // The last match was not known before the first one ended.
        let days = known(&career, "one", "final");
        let counts: Vec<usize> = days.iter().map(|(_, count)| *count).collect();
        assert_eq!(counts, [1, 1], "{seed}");
        assert!(days[1].0.as_str() >= "2027-03-13", "{days:?}");
    }
}

// spec: COMP-015
#[test]
fn a_tie_is_decided_on_the_last_day() {
    let us: TeamId = "team:us".parse().unwrap();
    let (mut ties, mut waits) = (0, 0);
    for seed in 0..40 {
        let career = season(league(US, 1, 1), seed);
        play_until(&career, "2027-02-10");
        let save = career.save.borrow();
        let all = stage(&save, "one", "all");
        let (regular, deciding) = all.split_at(3);
        let [first, last] = deciding else {
            assert!(deciding.is_empty(), "{seed}");
            continue;
        };
        ties += 1;
        for (number, one) in (4..).zip(deciding) {
            assert_eq!(one.number, number);
            assert_eq!(one.game.date, regular[2].game.date);
            assert_eq!(one.game.best_of.games(), 1);
            assert!(one.score.is_some());
        }
        // The winner of the first game plays the team that waited.
        assert_eq!(last.game.teams.1, winner(first));
        // A game of the user's team waits for the user, on the same day.
        let steps = career.steps.borrow();
        for step in steps.iter() {
            let is_ours = |one: &&DueMatch| {
                one.id.number > 3 && [&one.game.teams.0, &one.game.teams.1].contains(&&us)
            };
            if let Some(own) = step.new_matches.iter().find(is_ours) {
                waits += 1;
                assert_eq!(step.today, own.game.date, "{seed}");
                assert!(step.results.iter().all(|one| one.id != own.id), "{seed}");
            }
        }
    }
    assert!(ties > 3 && waits > ties, "{ties} {waits}");
}

#[test]
fn a_match_without_its_tournament_leads_nowhere() {
    let career = career(&["2027-02-10 us weak"]);
    play_match(&career).unwrap();
    assert_eq!(career.steps.borrow()[0].new_matches, []);
}
