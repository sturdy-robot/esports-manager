// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Articles that bring back what someone said before the match.

use super::quotes::{Quotes, quote, said_after, site};
use super::*;
use crate::Voice;

/// The one who provoked the other team is `l_talker`, and the target is `target`.
fn after_trash_talk(facts: &str) -> Match {
    let players = [
        ("target", "AnsweredBack GreatDay"),
        ("w", "Best"),
        ("l_talker", "LoserTalked"),
        ("l", ""),
    ];
    about(facts, &players)
}

// spec: PRES-020
#[test]
fn what_someone_said_comes_before_other_paragraphs() {
    let mut all = portal("a");
    add(&mut all, "a", "d_best", Place::Detail, "Best");
    add(&mut all, "a", "d_great", Place::Detail, "GreatDay");
    add(&mut all, "a", "d_sweep", Place::Detail, "Sweep");
    add(&mut all, "a", "d_said", Place::Detail, "LoserTalked");
    all.get_mut(&id("d_said")).unwrap().last_used = Some(9);
    let one = after_trash_talk("Sweep");
    for seed in 0..8 {
        let words = Words {
            excerpts: &all,
            quotes: &BTreeMap::new(),
        };
        let mut random = ChaCha8Rng::seed_from_u64(seed);
        let draft = compose(words, &[], &one, Tone::Any, &mut random).unwrap();
        let told = names(&draft);
        assert!(told.contains("d_said@l_talker"), "{told}");
    }
}

// spec: PRES-020
#[test]
fn someone_who_talked_can_have_another_paragraph() {
    let mut all = portal("a");
    add(&mut all, "a", "d_alone", Place::Detail, "=alone");
    add(&mut all, "a", "d_best", Place::Detail, "Best");
    add(&mut all, "a", "d_great", Place::Detail, "GreatDay");
    add(&mut all, "a", "d_said", Place::Detail, "LoserTalked");
    let players = [("w", "Best GreatDay"), ("l_talker", "WonAlone LoserTalked")];
    let one = about("", &players);
    // Nobody else gets two.
    let expected = "t_a s_a r_a d_alone@l_talker d_said@l_talker d_best@w";
    let told = told(&all, &[("alone", "WonAlone")], &one);
    assert_eq!(told.replace("d_great@w", "d_best@w"), expected);
}

// spec: PRES-011
#[test]
fn a_run_leads_and_the_words_follow() {
    let mut all = portal("a");
    add(&mut all, "a", "t_run", Place::Title, "=run");
    add(&mut all, "a", "r_run", Place::Result, "=run");
    add(&mut all, "a", "d_said", Place::Detail, "LoserTalked");
    let lines = [("run", "LoserHadWonAgainst")];
    let one = after_trash_talk("LoserHadWonAgainst");
    assert_eq!(told(&all, &lines, &one), "t_run s_a r_run d_said@l_talker");
}

// spec: PRES-021
#[test]
fn both_rivals_can_speak_about_what_was_said() {
    let mut quotes = Quotes::new();
    quote(&mut quotes, "any", Voice::Winner, "");
    quote(&mut quotes, "lost", Voice::Loser, "");
    quote(&mut quotes, "back", Voice::Player, "AnsweredBack");
    quote(&mut quotes, "sorry", Voice::Player, "LoserTalked");
    let mut site = site();
    add(&mut site, "a", "t_soon", Place::Title, "=soon");
    let one = after_trash_talk("");
    let found = |lines: &[(&str, &str)]| {
        let all = (0..32).map(|seed| said_after(seed, &site, &quotes, lines, &one));
        all.collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>()
    };
    let both = ["i_lost sorry l_talker", "i_won back target"];
    assert_eq!(found(&[("soon", "LoserTalked")]), both);
    // An article about something else keeps to its side.
    assert_eq!(found(&[]), ["i_won back target"]);
}

#[test]
fn a_quote_about_the_lead_comes_before_one_about_words() {
    let mut quotes = Quotes::new();
    quote(&mut quotes, "ended", Voice::Winner, "LoserHadWonAgainst");
    quote(&mut quotes, "back", Voice::Player, "AnsweredBack");
    let mut site = site();
    add(&mut site, "a", "t_run", Place::Title, "=run");
    let one = after_trash_talk("LoserHadWonAgainst");
    for seed in 0..8 {
        let lines = [("run", "LoserHadWonAgainst")];
        let said = said_after(seed, &site, &quotes, &lines, &one);
        assert!(said.starts_with("i_won ended"), "{said}");
    }
}
