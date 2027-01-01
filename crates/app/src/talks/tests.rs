// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{Approach, Effect, Outcome, Topic, days_later};

use super::{Ending, KeptTalk, Talk, answer};
use crate::save::fake::{OneTeam, personality};
use crate::test_world::career::{Career, career};
use crate::{NotMoved, go_on, play_match};

/// A career where someone of our team asked on the first day, and nobody
/// plays soon.
fn asked(topic: Topic) -> Career {
    let career = career(&["2027-02-27 us weak"]);
    {
        let mut save = career.save.borrow_mut();
        let talk = Talk {
            player: "player:ana".parse().unwrap(),
            topic,
            rival: "team:weak".parse().unwrap(),
            asked: save.now.today,
        };
        save.talks.push(KeptTalk {
            number: 1,
            talk,
            ending: None,
        });
    }
    career
}

/// Ana's morale and trust.
fn ana(career: &Career) -> (u8, u8) {
    let save = career.save.borrow();
    let ana = "player:ana".parse().unwrap();
    let morale = save.morale.get(&ana).map_or(50, |morale| (*morale).into());
    (
        morale,
        save.trust.get(&ana).map_or(50, |trust| (*trust).into()),
    )
}

fn ending(career: &Career, number: usize) -> Option<Ending> {
    career.save.borrow().talks[number - 1].ending
}

// spec: TALK-002
#[test]
fn an_answer_counts_once() {
    let career = asked(Topic::LosingStreak);
    answer(&career, 1, Approach::Listen).unwrap();
    let first = ending(&career, 1).unwrap();
    assert_eq!(first.approach, Some(Approach::Listen));
    assert_eq!(first.day.to_string(), career.today());
    assert_eq!((first.outcome, ana(&career)), (Outcome::Great, (72, 58)));
    answer(&career, 1, Approach::DemandMore).unwrap();
    answer(&career, 2, Approach::DemandMore).unwrap();
    assert_eq!((ending(&career, 1), ana(&career)), (Some(first), (72, 58)));
    assert_eq!(career.steps.borrow().len(), 1);
}

/// How one answer to Ana ends in each of 100 careers that differ only in luck.
fn outcomes(number: usize, approach: Approach, change: impl Fn(&mut OneTeam)) -> Vec<Outcome> {
    let one = |seed| {
        let career = asked(Topic::LosingStreak);
        {
            let mut save = career.save.borrow_mut();
            save.seed = seed;
            change(&mut save);
        }
        answer(&career, u32::try_from(number).unwrap(), approach).unwrap();
        ending(&career, number).unwrap().outcome
    };
    (0..100).map(one).collect()
}

/// How many of them went well.
fn good(outcomes: &[Outcome]) -> usize {
    let went_well = |outcome: &&Outcome| **outcome <= Outcome::Good;
    outcomes.iter().filter(went_well).count()
}

fn trusts(save: &mut OneTeam, points: i64) {
    let ana = "player:ana".parse().unwrap();
    let trust = domain::Trust::new(points).unwrap();
    save.trust.extend([(ana, trust)]);
}

#[test]
fn the_answer_depends_on_who_asked_and_how_much_they_trust() {
    let demanded = |change: &dyn Fn(&mut OneTeam)| {
        good(&outcomes(1, Approach::DemandMore, |save| change(save)))
    };
    let usual = demanded(&|_| ());
    let full = demanded(&|save| trusts(save, 100));
    let hungry = demanded(&|save| {
        let hungry = personality([90, 50, 50, 50, 10, 50]);
        save.personalities
            .extend([("player:ana".parse().unwrap(), hungry)]);
    });
    assert!(usual < 20 && (40..60).contains(&full), "{usual} {full}");
    assert_eq!(hungry, 100);
}

// spec: TALK-013
#[test]
fn a_day_is_the_same_whatever_the_coach_answers() {
    let all = |approach| outcomes(1, approach, |_| ());
    let listened = all(Approach::Listen);
    // To someone in the middle, both fit as well after losses.
    assert_eq!(all(Approach::Encourage), listened);
    for outcome in [Outcome::Great, Outcome::Good, Outcome::Cold] {
        assert!(listened.contains(&outcome), "{outcome:?}");
    }
}

// spec: TALK-012
#[test]
fn the_first_three_talks_go_better_for_some_coaches() {
    let well = |answered: u32, ignored: u32, effect| {
        let all = answered + ignored;
        let number = usize::try_from(all + 1).unwrap();
        let change = |save: &mut OneTeam| {
            save.effects = [effect].into();
            trusts(save, 60);
            let last = save.talks.pop().unwrap();
            save.talks.extend((1..=all).map(|number| KeptTalk {
                number,
                talk: last.talk.clone(),
                ending: Some(Ending {
                    day: last.talk.asked,
                    approach: (number <= answered).then_some(Approach::Listen),
                    outcome: Outcome::Good,
                }),
            }));
            save.talks.push(KeptTalk {
                number: all + 1,
                ..last
            });
        };
        good(&outcomes(number, Approach::DemandMore, change))
    };
    let better = Effect::BetterFirstTalks;
    let helped = [well(2, 0, better), well(2, 5, better)];
    let alone = [well(3, 0, better), well(0, 0, Effect::MoreTrust)];
    assert!(helped.iter().all(|all| *all > 35), "{helped:?}");
    assert!(alone.iter().all(|all| *all < 30), "{alone:?}");
}

// spec: NEWS-004
#[test]
fn time_stops_until_the_last_day_passes() {
    let career = asked(Topic::LosingStreak);
    go_on(&career, &[]).unwrap();
    assert_eq!(career.today(), "2027-02-12");
    // Nobody can leave a message without knowing it.
    go_on(&career, &[]).unwrap();
    go_on(&career, &[2]).unwrap();
    assert_eq!(career.today(), "2027-02-12");
    go_on(&career, &[1]).unwrap();
    let left = ending(&career, 1).unwrap();
    assert_eq!((left.approach, left.outcome), (None, Outcome::Ignored));
    assert_eq!(left.day.to_string(), "2027-02-12");
    // The next stop is the match, more than a week later.
    assert_eq!(
        (career.today(), ana(&career)),
        ("2027-02-27".to_owned(), (50, 41))
    );
}

#[test]
fn someone_who_left_the_team_stops_nothing() {
    let career = asked(Topic::LosingStreak);
    career.save.borrow_mut().talks[0].talk.player = "player:gone".parse().unwrap();
    go_on(&career, &[]).unwrap();
    assert_eq!(career.today(), "2027-02-27");
    assert_eq!(ending(&career, 1), None);
}

#[test]
fn an_answered_message_stops_nothing() {
    let career = asked(Topic::LosingStreak);
    answer(&career, 1, Approach::Listen).unwrap();
    go_on(&career, &[]).unwrap();
    assert_eq!(career.today(), "2027-02-27");
}

#[test]
fn trust_moves_on_the_first_day_of_a_month() {
    let career = career(&["2027-03-02 us weak"]);
    let trust = domain::Trust::new(60).unwrap();
    let id = "player:ana".parse().unwrap();
    career.save.borrow_mut().trust.extend([(id, trust)]);
    go_on(&career, &[]).unwrap();
    assert_eq!(ana(&career), (50, 59));
}

/// Plays our match of today as if it ended this way.
fn end(career: &Career, has_won: bool, day: &str, rival: &str) {
    let mut save = career.save.borrow_mut();
    save.now.today = day.parse().unwrap();
    let score = domain::Score::play(domain::BestOf::new(1).unwrap(), || has_won);
    let teams = (save.now.team.clone(), rival.parse().unwrap());
    let game = domain::Match {
        date: save.now.today,
        best_of: domain::BestOf::new(1).unwrap(),
        teams,
    };
    save.results.insert(0, (game, score));
}

/// Who asked, when and why, after the days go on.
fn who(career: &Career) -> Vec<(String, String, Topic)> {
    let save = career.save.borrow();
    let talks = save.talks.iter().map(|kept| &kept.talk);
    talks
        .map(|talk| (talk.player.to_string(), talk.asked.to_string(), talk.topic))
        .collect()
}

fn by_ana(day: &str, topic: Topic) -> (String, String, Topic) {
    ("player:ana".to_owned(), day.to_owned(), topic)
}

// spec: TALK-009
// spec: NEWS-001
#[test]
fn someone_asks_after_three_losses_in_a_row() {
    let career = career(&["2027-02-27 us weak"]);
    end(&career, true, "2027-02-06", "team:weak");
    end(&career, false, "2027-02-07", "team:weak");
    end(&career, false, "2027-02-09", "team:weak");
    go_on(&career, &[]).unwrap();
    assert_eq!(who(&career), []);
    end(&career, false, "2027-02-10", "team:weak");
    go_on(&career, &[]).unwrap();
    assert_eq!(who(&career), [by_ana("2027-02-11", Topic::LosingStreak)]);
    // Time stops on the day that it arrives.
    assert_eq!(career.today(), "2027-02-11");
}

// spec: TALK-011
#[test]
fn nobody_asks_twice_in_seven_days() {
    let career = career(&["2027-03-27 us weak"]);
    for day in ["2027-02-07", "2027-02-09", "2027-02-10"] {
        end(&career, false, day, "team:weak");
    }
    go_on(&career, &[]).unwrap();
    answer(&career, 1, Approach::Listen).unwrap();
    // The day after this one is the sixth since they asked.
    end(&career, false, "2027-02-16", "team:weak");
    play_match(&career).unwrap();
    career.steps.borrow_mut().clear();
    go_on(&career, &[]).unwrap();
    assert_eq!(who(&career).len(), 1);
    end(&career, false, "2027-02-17", "team:weak");
    go_on(&career, &[]).unwrap();
    let second = by_ana("2027-02-18", Topic::LosingStreak);
    assert_eq!(who(&career)[1..], [second]);
    let asked = career.save.borrow().talks[0].talk.asked;
    assert_eq!(days_later(asked, 7).to_string(), "2027-02-18");
}

// spec: TALK-010
#[test]
fn someone_asks_after_a_win_over_a_much_better_team() {
    let after_win = |ours: i64, rival: &str| {
        let career = career(&["2027-02-27 us weak"]);
        {
            let mut save = career.save.borrow_mut();
            let players = [
                (
                    "player:ana",
                    crate::test_world::player("Ana", "2006-03-14", "team:us", ours),
                ),
                (
                    "player:bia",
                    crate::test_world::player("Bia", "2006-03-14", "team:weak", 70),
                ),
            ];
            let fresh = crate::save::fake::OneTeam::us(None, crate::test_world::content([]));
            let old = std::mem::replace(&mut *save, fresh);
            *save = old.with(crate::test_world::content(players));
        }
        end(&career, true, "2027-02-10", rival);
        go_on(&career, &[]).unwrap();
        who(&career)
    };
    let surprise = [by_ana("2027-02-11", Topic::SurpriseWin)];
    assert_eq!(after_win(65, "team:weak"), surprise);
    assert_eq!(after_win(66, "team:weak"), []);
    // A team without players is no surprise.
    assert_eq!(after_win(65, "team:empty"), []);
}

#[test]
fn an_old_result_makes_nobody_ask() {
    let career = career(&["2027-02-27 us weak"]);
    for day in ["2027-02-05", "2027-02-06", "2027-02-07"] {
        end(&career, false, day, "team:weak");
    }
    career.save.borrow_mut().now.today = "2027-02-10".parse().unwrap();
    go_on(&career, &[]).unwrap();
    assert_eq!(who(&career), []);
}

#[test]
fn an_answer_that_is_not_kept_changes_nothing() {
    let career = Career {
        space: 0,
        ..asked(Topic::LosingStreak)
    };
    assert_eq!(answer(&career, 1, Approach::Listen), Err(NotMoved::Full));
    assert_eq!((ending(&career, 1), ana(&career)), (None, (50, 50)));
}
