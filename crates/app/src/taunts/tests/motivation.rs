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
        of_match: id("cup", 1),
        moment: Moment::BeforeMatch,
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

/// How often Bia's team wins a game today, after Ana provoked her on the evening of
/// one of their matches. Each of those has a day and a score.
fn rematch(games: &[Game<'_>], after: u16, change: impl Fn(&mut KeptTaunt)) -> u32 {
    let mut games = games.to_vec();
    games.push(TWICE[0]);
    let mut save = save(&games);
    let mut kept = provoked(false, Reaction::Motivated);
    kept.about.moment = Moment::AfterWin;
    kept.about.of_match = id("cup", after);
    kept.day = games[usize::from(after) - 1].0.parse().unwrap();
    change(&mut kept);
    save.taunts = vec![kept];
    let mut feelings = Feelings::read(&mut save).unwrap();
    let nobody = "team:nobody".parse().unwrap();
    let played = play_day(&mut save, today(), &nobody, &mut feelings).unwrap();
    played.results[0].chance.times()
}

// spec: PRES-024
#[test]
fn someone_provoked_after_a_defeat_wants_a_rematch() {
    let usual = Chance::ALWAYS / 2;
    let first = ("2027-01-02", "team:us", "team:strong", Some((1, 0)));
    let second = ("2027-01-16", "team:strong", "team:us", Some((1, 0)));
    let other = ("2027-01-16", "team:strong", "team:weak", Some((1, 0)));
    assert_eq!(rematch(&[first], 1, |_| ()), usual + 30);
    assert_eq!(rematch(&[first, other], 1, |_| ()), usual + 30);
    // They already had their rematch.
    assert_eq!(rematch(&[first, second], 1, |_| ()), usual);
    assert_eq!(rematch(&[first, second], 2, |_| ()), usual + 30);
    // It ends with the split.
    let in_another = |kept: &mut KeptTaunt| kept.about.of_match.split = key("two");
    assert_eq!(rematch(&[first], 1, in_another), usual);
    let of_stage = |kept: &mut KeptTaunt| kept.about.of_match.stage = key("two");
    assert_eq!(rematch(&[first], 1, of_stage), usual);
    let elsewhere = |kept: &mut KeptTaunt| {
        kept.about.of_match.tournament = "tournament:other".parse().unwrap();
    };
    assert_eq!(rematch(&[first], 1, elsewhere), usual);
    // What was said before an earlier match is over.
    let before = |kept: &mut KeptTaunt| kept.about.moment = Moment::BeforeMatch;
    assert_eq!(rematch(&[first], 1, before), usual);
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
