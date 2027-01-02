// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a coach can do about a provocation. In these careers Ana is ours, and Bia
//! plays against her.

use domain::{Approach, Stand, TeamId, Topic};

use super::*;
use crate::taunts::{NextMeeting, Side, open_taunt};
use crate::test_world::career::{Career, career};
use crate::{Action, KeptTalk, Response, Save, Talk, play_match, stand_by, talk_about};

/// The article that a test is about.
const ARTICLE: u32 = 7;

fn team(name: &str) -> TeamId {
    format!("team:{name}").parse().unwrap()
}

/// A career with a match in two days. Yesterday one of the two provoked the other.
fn provoked(talker: &str, change: impl FnOnce(&mut KeptTaunt)) -> Career {
    let career = career(&["2027-02-12 us weak"]);
    let mut save = career.save.borrow_mut();
    let (ana, bia) = ((name("ana"), team("us")), (name("bia"), team("weak")));
    let (talker, rival) = if talker == "ana" {
        (ana, bia)
    } else {
        (bia, ana)
    };
    let mut kept = KeptTaunt {
        article: ARTICLE,
        day: domain::days_before(save.now.today, 1),
        about: AboutTaunt {
            of_match: id("cup", 1),
            moment: Moment::BeforeMatch,
            talker,
            rival,
            is_about_team: false,
            is_talker_second: false,
            reaction: Reaction::Motivated,
        },
        said: "quote:taunt".parse().unwrap(),
        response: None,
    };
    change(&mut kept);
    save.taunts = vec![kept];
    drop(save);
    career
}

fn morale(career: &Career) -> u8 {
    let morale = &career.save.borrow().morale;
    morale.get(&name("ana")).map_or(50, |one| (*one).into())
}

fn response(career: &Career) -> Option<Response> {
    career.save.borrow().taunts[0].response
}

fn topics(career: &Career) -> Vec<Topic> {
    let talks = &career.save.borrow().talks;
    talks.iter().map(|kept| kept.talk.topic).collect()
}

// spec: PRES-018
#[test]
fn a_coach_talks_once_to_someone_who_was_provoked() {
    let career = provoked("bia", |_| ());
    talk_about(&career, ARTICLE, Approach::Listen).unwrap();
    let first = morale(&career);
    assert_ne!(first, 50);
    let talks = career.save.borrow().talks.clone();
    let [kept] = &talks[..] else {
        panic!("{talks:?}");
    };
    let ending = kept.ending.unwrap();
    assert_eq!((kept.number, ending.approach), (1, Some(Approach::Listen)));
    assert_eq!(
        (&kept.talk.player, &kept.talk.rival),
        (&name("ana"), &team("weak"))
    );
    assert_eq!(kept.talk.topic, Topic::Provoked);
    assert_eq!(ending.day, kept.talk.asked);
    let told = response(&career).unwrap();
    assert_eq!((told.day, told.action), (ending.day, Action::Talk(1)));
    // Pressing the button twice counts once.
    talk_about(&career, ARTICLE, Approach::DemandMore).unwrap();
    assert_eq!((morale(&career), topics(&career).len()), (first, 1));
    assert_eq!(career.steps.borrow().len(), 1);
}

#[test]
fn a_talk_knows_whether_it_hurt() {
    let career = provoked("bia", |kept| kept.about.reaction = Reaction::Hurt);
    talk_about(&career, ARTICLE, Approach::Listen).unwrap();
    assert_eq!(topics(&career), [Topic::HurtByRival]);
}

/// A talk that started today.
fn talk(number: u32, topic: Topic) -> KeptTalk {
    KeptTalk {
        number,
        talk: Talk {
            player: name("ana"),
            topic,
            rival: team("weak"),
            asked: "2027-02-10".parse().unwrap(),
        },
        ending: None,
    }
}

// spec: TALK-001
#[test]
fn a_coach_starts_two_talks_a_day() {
    let after = |topics: [Topic; 2], days: u8| {
        let career = provoked("bia", |_| ());
        {
            let mut save = career.save.borrow_mut();
            let talks = (3..).zip(topics).map(|(number, one)| {
                let mut kept = talk(number, one);
                kept.talk.asked = domain::days_before(save.now.today, days);
                kept
            });
            save.talks = talks.collect();
        }
        talk_about(&career, ARTICLE, Approach::Listen).unwrap();
        let talks = &career.save.borrow().talks;
        talks.get(2).map(|kept| kept.number)
    };
    assert_eq!(after([Topic::Provoked, Topic::HurtByRival], 0), None);
    // One that a player started doesn't count, and neither does yesterday's.
    assert_eq!(after([Topic::Provoked, Topic::LosingStreak], 0), Some(5));
    assert_eq!(after([Topic::Provoked, Topic::HurtByRival], 1), Some(5));
}

// spec: PRES-013
#[test]
fn a_coach_can_back_a_player_or_tone_them_down() {
    let after = |stand| {
        let career = provoked("ana", |_| ());
        stand_by(&career, ARTICLE, stand).unwrap();
        let first = morale(&career);
        assert_eq!(response(&career).unwrap().action, Action::Stand(stand));
        for stand in Stand::ALL {
            stand_by(&career, ARTICLE, stand).unwrap();
        }
        assert_eq!((morale(&career), career.steps.borrow().len()), (first, 1));
        first
    };
    assert!((53..=55).contains(&after(Stand::Back)));
    assert!((47..=49).contains(&after(Stand::ToneDown)));
}

#[test]
fn a_coach_can_only_do_what_fits() {
    let untouched = |career: &Career| {
        talk_about(career, ARTICLE, Approach::Listen).unwrap();
        career.steps.borrow().is_empty()
    };
    // They did it themselves, or it was about everyone.
    assert!(untouched(&provoked("ana", |_| ())));
    assert!(untouched(&provoked("bia", |kept| {
        kept.about.is_about_team = true;
    })));
    for career in [
        provoked("bia", |_| ()),
        provoked("ana", |kept| kept.about.talker.1 = team("other")),
    ] {
        stand_by(&career, ARTICLE, Stand::Back).unwrap();
        stand_by(&career, ARTICLE + 1, Stand::Back).unwrap();
        assert_eq!(career.steps.borrow().len(), 0);
    }
}

// spec: PRES-019
#[test]
fn it_is_too_late_after_the_match() {
    let career = provoked("ana", |_| ());
    let is_open = || {
        let mut save = career.save.borrow_mut();
        let open = open_taunt(&mut *save, ARTICLE).unwrap();
        open.map(|one| (one.side, one.next))
    };
    let match_day = NextMeeting::On("2027-02-12".parse().unwrap());
    assert_eq!(is_open(), Some((Side::Talker, match_day)));
    while career.today() != "2027-02-12" {
        go_on(&career, &[]).unwrap();
    }
    assert_eq!(is_open(), Some((Side::Talker, match_day)));
    play_match(&career).unwrap();
    assert_eq!(is_open(), None);
    let steps = career.steps.borrow().len();
    stand_by(&career, ARTICLE, Stand::Back).unwrap();
    assert_eq!(career.steps.borrow().len(), steps);
}

// spec: PRES-023
#[test]
fn after_a_defeat_there_is_time_until_the_next_match() {
    let career = career(&["2027-02-20 us strong"]);
    let yesterday = "2027-02-09".parse().unwrap();
    {
        let mut save = career.save.borrow_mut();
        let mut kept = rest::earlier(1, "bia", "ana");
        kept.day = yesterday;
        kept.about.moment = Moment::AfterWin;
        save.taunts = vec![kept];
        let mut lost = save.due[0].game.clone();
        lost.date = yesterday;
        let score = domain::Score::new(lost.best_of, 2, 0).unwrap();
        save.results = vec![(lost, score)];
    }
    let is_open = || {
        let mut save = career.save.borrow_mut();
        let open = open_taunt(&mut *save, 1).unwrap();
        open.map(|one| (one.side, one.next))
    };
    // The split has no match without a result, until this one is known.
    assert_eq!(is_open(), Some((Side::Target, NextMeeting::NotThisSplit)));
    let known = played_cup::save(league(TEAMS, 2, 1), &[NEXT]).matches;
    career.save.borrow_mut().matches = known;
    assert_eq!(is_open(), Some((Side::Target, NextMeeting::Perhaps)));
    career.save.borrow_mut().matches.clear();
    // Many teams play on two days in a row.
    let mut again = career.save.borrow().results[0].clone();
    again.0.date = "2027-02-10".parse().unwrap();
    career.save.borrow_mut().results.insert(0, again);
    assert_eq!(is_open(), None);
    career.save.borrow_mut().results.remove(0);
    go_on(&career, &[]).unwrap();
    assert_eq!(career.today(), "2027-02-20");
    assert_eq!(is_open(), Some((Side::Target, NextMeeting::NotThisSplit)));
    play_match(&career).unwrap();
    assert_eq!(is_open(), None);
}

// spec: PRES-013
#[test]
fn someone_toned_down_is_quiet_for_28_days() {
    let talk = |days, stand| {
        let mut save = save(&[NEXT]);
        let mut kept = rest::earlier(days + 3, "ana", "bia");
        kept.response = Some(Response {
            day: domain::days_before(today(), days),
            action: Action::Stand(stand),
        });
        save.taunts = vec![kept];
        talkers(&nights(&mut save, &[]))
    };
    assert_eq!(talk(27, Stand::ToneDown), set(&["bia"]));
    assert_eq!(talk(28, Stand::ToneDown), set(&["ana", "bia"]));
    assert_eq!(talk(27, Stand::Back), set(&["ana", "bia"]));
}

#[test]
fn a_coachs_own_talk_keeps_nobody_from_asking() {
    let asks = |topic| {
        let career = career(&["2027-02-10 us weak"]);
        let mut save = career.save.borrow_mut();
        save.talks = vec![talk(1, topic)];
        let today = save.now().unwrap().today;
        let lost = save.due[0].game.clone();
        let score = domain::Score::new(lost.best_of, 0, 2).unwrap();
        save.results = vec![(lost, score); 3];
        let tomorrow = domain::days_later(today, 1);
        crate::talks::who_asks(&mut *save, today, tomorrow)
            .unwrap()
            .is_some()
    };
    assert!(asks(Topic::Provoked));
    assert!(!asks(Topic::LosingStreak));
}
