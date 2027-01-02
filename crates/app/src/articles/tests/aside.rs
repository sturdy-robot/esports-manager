// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What comes below an article in which Ana provokes our Bia.

use domain::{BestOf, Match, Moment, Topic, days_before, days_later};

use super::taunts::{BOTH, with_taunt};
use super::*;
use crate::articles::{NextMeeting, TargetAside};
use crate::test_world::career::id;
use crate::test_world::league;
use crate::test_world::played_cup::{self, TEAMS};
use crate::{
    Action, Approach, ArticleAside, DueMatch, Ending, KeptTalk, KeptTaunt, Outcome, Reaction,
    Response, Stand, Talk, TalkAbout,
};

/// A save with a match in two days.
fn save_with(change: impl FnOnce(&mut KeptTaunt)) -> OneTeam {
    let mut save = with_taunt(&BOTH, false);
    let ArticleContent::Taunt(taunt) = &save.archive.1[0].article.content else {
        panic!("no provocation");
    };
    let today = save.now.today;
    let mut kept = KeptTaunt {
        article: 1,
        day: days_before(today, 1),
        about: taunt.about.clone(),
        said: "quote:taunt".parse().unwrap(),
        response: None,
    };
    change(&mut kept);
    save.taunts = vec![kept];
    save.due = vec![DueMatch {
        id: id("cup", 1),
        game: Match {
            date: days_later(today, 2),
            best_of: BestOf::new(3).unwrap(),
            teams: ("team:strong".parse().unwrap(), "team:us".parse().unwrap()),
        },
    }];
    save
}

fn aside(save: &mut OneTeam) -> Option<ArticleAside> {
    article(save, 1, "en").unwrap().unwrap().aside
}

fn target(save: &mut OneTeam) -> TargetAside {
    match aside(save) {
        Some(ArticleAside::Target(target)) => target,
        other => panic!("{other:?}"),
    }
}

/// A talk with Bia that the user started today.
fn talk(number: u32) -> KeptTalk {
    let day = "2027-01-23".parse().unwrap();
    KeptTalk {
        number,
        talk: Talk {
            player: "player:bia".parse().unwrap(),
            topic: Topic::Provoked,
            rival: "team:strong".parse().unwrap(),
            asked: day,
        },
        ending: Some(Ending {
            day,
            approach: Some(domain::Approach::BeDirect),
            outcome: domain::Outcome::Cold,
        }),
    }
}

// spec: PRES-018
#[test]
fn an_article_shows_how_our_player_took_it() {
    let mut save = save_with(|kept| kept.about.reaction = domain::Reaction::Hurt);
    let aside = target(&mut save);
    assert_eq!(aside.player.unwrap().nickname, "Bia");
    assert_eq!(aside.rival, "Ana");
    assert_eq!(aside.next, NextMeeting::On("2027-01-25".to_owned()));
    assert_eq!((aside.reaction, aside.wording), (Reaction::Hurt, 1));
    assert_eq!(aside.talk, TalkAbout::Ready);
    save.talks = vec![talk(1), talk(2)];
    assert_eq!(target(&mut save).talk, TalkAbout::NoneLeft);
    // Afterwards it shows what came of it.
    save.taunts[0].response = Some(Response {
        day: save.now.today,
        action: Action::Talk(2),
    });
    let over = TalkAbout::Over {
        approach: Approach::BeDirect,
        outcome: Outcome::Cold,
    };
    assert_eq!(target(&mut save).talk, over);
    save.talks.pop();
    assert!(article(&mut save, 1, "en").is_err());
}

#[test]
fn a_whole_team_has_no_single_player() {
    let mut save = save_with(|kept| kept.about.is_about_team = true);
    assert_eq!(target(&mut save).player, None);
}

// spec: PRES-023
#[test]
fn after_a_win_nobody_knows_when_they_meet_again() {
    let mut save = save_with(|kept| kept.about.moment = Moment::AfterWin);
    save.due.clear();
    assert_eq!(target(&mut save).next, NextMeeting::NotThisSplit);
    let next = [("2027-01-30", "team:weak", "team:strong", None)];
    save.matches = played_cup::save(league(TEAMS, 2, 1), &next).matches;
    assert_eq!(target(&mut save).next, NextMeeting::Perhaps);
}

// spec: PRES-013
#[test]
fn an_article_shows_what_our_player_started() {
    let talker = |reaction, response: Option<domain::Stand>| {
        let mut save = save_with(|kept| {
            let about = &mut kept.about;
            std::mem::swap(&mut about.talker, &mut about.rival);
            about.reaction = reaction;
            let day = kept.day;
            kept.response = response.map(|stand| Response {
                day,
                action: Action::Stand(stand),
            });
        });
        match aside(&mut save) {
            Some(ArticleAside::Talker(talker)) => talker,
            other => panic!("{other:?}"),
        }
    };
    let calm = talker(domain::Reaction::Unmoved, None);
    assert_eq!(calm.player.nickname, "Bia");
    assert_eq!(calm.rivals.id, "team:strong");
    assert_eq!(calm.next, NextMeeting::On("2027-01-25".to_owned()));
    assert_eq!(calm.wording, 1);
    assert_eq!((calm.will_want_revenge, calm.stand), (false, None));
    assert_eq!(calm.quiet_days, 28);
    let hot = talker(domain::Reaction::Motivated, Some(domain::Stand::ToneDown));
    assert_eq!(
        (hot.will_want_revenge, hot.stand),
        (true, Some(Stand::ToneDown))
    );
}

// spec: PRES-019
#[test]
fn nothing_comes_below_an_article_after_the_match() {
    let mut save = save_with(|_| ());
    save.due.clear();
    assert_eq!(aside(&mut save), None);
    let mut others = save_with(|kept| kept.about.rival.1 = "team:weak".parse().unwrap());
    assert_eq!(aside(&mut others), None);
}
