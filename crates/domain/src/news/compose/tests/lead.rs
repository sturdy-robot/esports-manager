// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

// spec: NEWS-018
#[test]
fn the_storyline_leads_the_title_and_a_paragraph() {
    let mut all = portal("a");
    add(&mut all, "a", "t_upset", Place::Title, "=upset");
    add(&mut all, "a", "t_wins", Place::Title, "WinnerWon");
    add(&mut all, "a", "d_upset", Place::Detail, "=upset");
    add(&mut all, "a", "d_wins", Place::Detail, "WinnerWon");
    let lines = [("upset", "Upset")];
    let one = about("Upset WinnerWon", &[]);
    assert_eq!(told(&all, &lines, &one), "t_upset s_a r_a d_upset d_wins");
    let with_lead = draft(&all, &lines, &one, Tone::Any).unwrap();
    assert_eq!((with_lead.lead, with_lead.about), (Some(0), facts("Upset")));
    let without = draft(&all, &[], &one, Tone::Any).unwrap();
    assert_eq!(without.lead, None);
    let is_about_wins = names(&without).starts_with("t_wins");
    assert_eq!(without.about.len(), usize::from(is_about_wins));
    // The result can tell it, and then no other paragraph does.
    add(&mut all, "a", "r_upset", Place::Result, "=upset");
    assert_eq!(told(&all, &lines, &one), "t_upset s_a r_upset d_wins");
}

#[test]
fn a_title_about_a_part_of_the_storyline_is_the_next_best() {
    let mut all = portal("a");
    add(&mut all, "a", "d_lead", Place::Detail, "=lead");
    add(&mut all, "a", "t_part", Place::Title, "Upset");
    add(&mut all, "a", "t_other", Place::Title, "Sweep");
    add(&mut all, "a", "t_both", Place::Title, "Upset Sweep");
    let lines = [("lead", "Upset Final")];
    let one = about("Upset Final Sweep", &[]);
    assert_eq!(told(&all, &lines, &one), "t_part s_a r_a d_lead");
}

#[test]
fn a_portal_leads_with_the_first_storyline_it_has_words_for() {
    let mut all = portal("a");
    add(&mut all, "a", "t_second", Place::Title, "=second");
    add(&mut all, "a", "t_third", Place::Title, "=third");
    // A summary alone isn't enough to lead.
    add(&mut all, "a", "s_first", Place::Summary, "=first");
    let lines = [("first", "Final"), ("second", "Upset"), ("third", "Sweep")];
    let one = about("Upset Sweep Final", &[]);
    let draft = draft(&all, &lines, &one, Tone::Any).unwrap();
    assert_eq!((draft.lead, &*names(&draft)), (Some(1), "t_second s_a r_a"));
}

// spec: NEWS-014
#[test]
fn a_harsh_excerpt_depends_on_the_tone() {
    let mut all = portal("a");
    add(&mut all, "a", "t_harsh", Place::Title, "");
    all.get_mut(&id("t_harsh")).unwrap().rule.is_harsh = true;
    all.get_mut(&id("t_harsh")).unwrap().last_used = Some(3);
    let with = |tone| names(&draft(&all, &[], &about("", &[]), tone).unwrap());
    assert_eq!(with(Tone::Kind), "t_a s_a r_a");
    assert_eq!(with(Tone::Any), "t_a s_a r_a");
    assert_eq!(with(Tone::Harsh), "t_harsh s_a r_a");
}

// spec: NEWS-025
#[test]
fn the_storyline_comes_before_harsh_words() {
    let mut all = portal("a");
    for (name, place, subject) in [
        ("t_final", Place::Title, "=title_won"),
        ("t_harsh", Place::Title, ""),
        ("r_harsh", Place::Result, ""),
        ("d_wins", Place::Detail, "WinnerWon"),
        ("d_harsh", Place::Detail, "Sweep"),
        ("d_final", Place::Detail, "=title_won"),
    ] {
        add(&mut all, "a", name, place, subject);
        all.get_mut(&id(name)).unwrap().rule.is_harsh = name.ends_with("harsh");
    }
    for name in ["t_harsh", "r_harsh", "d_harsh"] {
        all.get_mut(&id(name)).unwrap().last_used = Some(3);
    }
    add(&mut all, "a", "d_lost", Place::Detail, "LoserLost");
    let one = about("Final WinnerWon Sweep LoserLost", &[]);
    let lines = [("title_won", "Final")];
    let harsh = names(&draft(&all, &lines, &one, Tone::Harsh).unwrap());
    let all: Vec<_> = harsh.split(' ').collect();
    assert_eq!(all[..4], ["t_final", "s_a", "r_harsh", "d_final"]);
    assert!(all[4..].contains(&"d_harsh"), "{harsh}");
}

// spec: NEWS-026
#[test]
fn a_summary_says_more_about_the_storyline_before_it_says_nothing_new() {
    let mut all = portal("a");
    add(&mut all, "a", "t_final", Place::Title, "=title_won");
    add(&mut all, "a", "s_final", Place::Summary, "=title_won");
    let lines = [("title_won", "Final")];
    let one = about("Final Sweep", &[]);
    assert_eq!(told(&all, &lines, &one), "t_final s_final r_a");
    add(&mut all, "a", "s_sweep", Place::Summary, "Sweep");
    assert_eq!(told(&all, &lines, &one), "t_final s_sweep r_a");
    assert_eq!(
        told(&all, &lines, &about("Final", &[])),
        "t_final s_final r_a"
    );
}

// spec: NEWS-019
#[test]
fn a_paragraph_does_not_repeat_the_summary() {
    let mut all = portal("a");
    add(&mut all, "a", "s_sweep", Place::Summary, "Sweep");
    add(&mut all, "a", "d_sweep", Place::Detail, "Sweep");
    add(&mut all, "a", "d_final", Place::Detail, "=title_won");
    add(&mut all, "a", "t_final", Place::Title, "=title_won");
    let lines = [("title_won", "Final")];
    let one = about("Final Sweep", &[]);
    assert_eq!(told(&all, &lines, &one), "t_final s_sweep r_a d_final");
    // More about the storyline can have a paragraph too.
    all.remove(&id("s_sweep"));
    add(&mut all, "a", "s_final", Place::Summary, "=title_won");
    assert_eq!(
        told(&all, &lines, &one),
        "t_final s_final r_a d_final d_sweep"
    );
}

// spec: NEWS-019
#[test]
fn the_result_does_not_repeat_the_summary() {
    let mut all = portal("a");
    for (name, place, subject) in [
        ("t_final", Place::Title, "=title_won"),
        ("s_sweep", Place::Summary, "Sweep"),
        ("r_sweep", Place::Result, "Sweep"),
    ] {
        add(&mut all, "a", name, place, subject);
    }
    // The plain result was used a moment ago, and it still is the only one left.
    all.get_mut(&id("r_a")).unwrap().last_used = Some(3);
    let lines = [("title_won", "Final")];
    let one = about("Final Sweep", &[]);
    assert_eq!(told(&all, &lines, &one), "t_final s_sweep r_a");
}

// spec: NEWS-018
#[test]
fn the_lead_has_the_first_paragraph_of_two_storylines() {
    let mut all = portal("a");
    add(&mut all, "a", "t_final", Place::Title, "=title_won");
    add(&mut all, "a", "d_final", Place::Detail, "=title_won");
    add(&mut all, "a", "d_sweep", Place::Detail, "=easy");
    all.get_mut(&id("d_final")).unwrap().last_used = Some(3);
    let lines = [("title_won", "Final"), ("easy", "Sweep")];
    assert_eq!(
        told(&all, &lines, &about("Final Sweep", &[])),
        "t_final s_a r_a d_final d_sweep"
    );
}

// Without a lead, a summary for another storyline is never used.
#[test]
fn a_summary_needs_its_own_storyline_to_lead() {
    let mut all = portal("a");
    add(&mut all, "a", "t_final", Place::Title, "=title_won");
    add(&mut all, "a", "s_wins", Place::Summary, "=wins");
    let lines = [("title_won", "Final"), ("wins", "WinnerWon")];
    let one = about("Final WinnerWon", &[]);
    assert_eq!(told(&all, &lines, &one), "t_final s_a r_a");
}
