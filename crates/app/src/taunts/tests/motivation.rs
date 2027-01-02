// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::Chance;

use super::*;
use crate::results::play_day;

/// Today's match and the next one between the same two teams.
const TWICE: [Game<'_>; 2] = [
    (TODAY, "team:strong", "team:us", None),
    ("2027-01-30", "team:strong", "team:us", None),
];

/// Ana provoked Bia, or Bia's whole team, before today's match.
fn provoked(is_about_team: bool, reaction: Reaction) -> KeptTaunt {
    let about = AboutTaunt {
        next: id("cup", 1),
        talker: (name("ana"), "team:us".parse().unwrap()),
        rival: (name("bia"), "team:strong".parse().unwrap()),
        is_about_team,
        is_talker_second: true,
        reaction,
    };
    KeptTaunt {
        article: 1,
        day: domain::days_before(today(), 2),
        about,
        said: "quote:taunt".parse().unwrap(),
        response: None,
    }
}

/// How often Bia's team wins a game of the match on this day.
fn chance(taunts: &[KeptTaunt], day: &str) -> u32 {
    let mut save = save(&TWICE);
    save.taunts = taunts.to_vec();
    save.due.retain(|one| one.game.date == day.parse().unwrap());
    let mut feelings = Feelings::read(&mut save).unwrap();
    let nobody = "team:nobody".parse().unwrap();
    let played = play_day(&mut save, day.parse().unwrap(), &nobody, &mut feelings).unwrap();
    let [result] = &played.results[..] else {
        panic!("{played:?}");
    };
    result.chance.times()
}

// spec: PRES-012
#[test]
fn a_provoked_player_plays_better_once() {
    let usual = Chance::ALWAYS / 2;
    let hot = [provoked(false, Reaction::Motivated)];
    assert_eq!(chance(&[], TODAY), usual);
    // One more OVR point for the only starter.
    assert_eq!(chance(&hot, TODAY), usual + 30);
    assert_eq!(chance(&hot, "2027-01-30"), usual);
    for reaction in [Reaction::Unmoved, Reaction::Hurt] {
        assert_eq!(chance(&[provoked(false, reaction)], TODAY), usual);
    }
}

#[test]
fn motivation_does_not_add_up() {
    let twice = [false, true].map(|team| provoked(team, Reaction::Motivated));
    assert_eq!(chance(&twice, TODAY), Chance::ALWAYS / 2 + 30);
}

#[test]
fn a_whole_team_can_be_motivated() {
    let of_rival = |is_about_team| {
        let mut kept = provoked(is_about_team, Reaction::Motivated);
        // Someone else of Bia's team, who doesn't play today.
        kept.about.rival.0 = name("caio");
        chance(&[kept], TODAY)
    };
    let usual = Chance::ALWAYS / 2;
    assert_eq!([false, true].map(of_rival), [usual, usual + 30]);
}
