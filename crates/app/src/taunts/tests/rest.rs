// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Ana provoked Bia this many days ago.
pub(super) fn earlier(days: u8, talker: &str, rival: &str) -> KeptTaunt {
    let team = |player: &str| {
        let team = if player == "ana" {
            "team:us"
        } else {
            "team:strong"
        };
        (name(player), team.parse().unwrap())
    };
    let about = AboutTaunt {
        of_match: id("cup", 9),
        moment: Moment::BeforeMatch,
        talker: team(talker),
        rival: team(rival),
        is_about_team: false,
        is_talker_second: false,
        reaction: Reaction::Unmoved,
    };
    KeptTaunt {
        article: 1,
        day: domain::days_before(today(), days),
        about,
        said: "quote:taunt".parse().unwrap(),
        response: None,
    }
}

// spec: PRES-009
#[test]
fn nobody_does_it_again_too_soon() {
    let talk = |days, talker, rival| {
        let mut save = save(&[NEXT]);
        save.taunts = vec![earlier(days, talker, rival)];
        talkers(&nights(&mut save, &[]))
    };
    assert_eq!(talk(13, "ana", "bia"), set(&["bia"]));
    assert_eq!(talk(14, "ana", "bia"), set(&["ana", "bia"]));
    // Bia did it, and a teammate of hers was the target.
    assert_eq!(talk(6, "bia", "ana"), set(&["ana"]));
    let both = |days| {
        let mut save = save(&[NEXT]);
        save.taunts = vec![earlier(13, "bia", "ana"), earlier(days, "caio", "bia")];
        talkers(&nights(&mut save, &[]))
    };
    assert_eq!(both(6), set(&[]));
    assert_eq!(both(7), set(&["ana"]));
}

// spec: PRES-009
#[test]
fn two_players_have_one_article_before_their_match() {
    let answer = |about: fn(&mut AboutTaunt)| {
        let mut save = save(&[NEXT]);
        let mut one = earlier(1, "bia", "ana");
        one.about.of_match = id("cup", 1);
        about(&mut one.about);
        save.taunts = vec![one];
        talkers(&nights(&mut save, &[]))
    };
    assert_eq!(answer(|_| ()), set(&[]));
    assert_eq!(answer(|one| one.of_match = id("cup", 2)), set(&["ana"]));
    assert_eq!(answer(|one| one.rival.0 = name("caio")), set(&["ana"]));
    assert_eq!(answer(|one| one.talker.0 = name("caio")), set(&["ana"]));
}
