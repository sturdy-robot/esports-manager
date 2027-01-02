// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

// spec: NEWS-028
#[test]
fn an_article_ends_with_what_comes_next() {
    let mut all = portal("a");
    let next = Gap::name("winner_next");
    for (name, place, subject) in [
        ("d_sweep", Place::Detail, "Sweep"),
        ("d_best", Place::Detail, "Best"),
        ("d_first", Place::Detail, "WinnerFirst"),
        ("d_last", Place::Detail, "LoserLast"),
        ("n_any", Place::Next, ""),
        ("n_out", Place::Next, "LoserOut"),
    ] {
        add(&mut all, "a", name, place, subject);
    }
    all.get_mut(&id("n_any")).unwrap().gaps = [next].into();
    all.get_mut(&id("n_out")).unwrap().last_used = Some(2);
    let mut one = about("Sweep WinnerFirst LoserLast", &[("x", "Best")]);
    // It comes after the other three, whatever they are about.
    let whole = told(&all, &[], &one);
    assert_eq!(whole.split(' ').count(), 7, "{whole}");
    assert!(whole.ends_with(" n_any"), "{whole}");
    one.unknown = Some(next);
    assert!(!told(&all, &[], &one).contains("n_"));
    one.facts.extend(facts("LoserOut"));
    assert!(told(&all, &[], &one).ends_with(" n_out"));

    // A paragraph that already named the next match is enough.
    let mut all = portal("a");
    add(&mut all, "a", "d_first", Place::Detail, "WinnerFirst");
    add(&mut all, "a", "n_any", Place::Next, "");
    all.get_mut(&id("n_any")).unwrap().gaps = [next].into();
    let one = about("WinnerFirst", &[]);
    assert_eq!(told(&all, &[], &one), "t_a s_a r_a d_first n_any");
    all.get_mut(&id("d_first")).unwrap().gaps = [Gap::name("loser_next")].into();
    assert_eq!(told(&all, &[], &one), "t_a s_a r_a d_first");
}
