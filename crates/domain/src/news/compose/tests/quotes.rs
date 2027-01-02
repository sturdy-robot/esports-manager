// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::{AvailableQuote, Description, QuoteId, QuoteRule, Voice};

pub(super) type Quotes = BTreeMap<QuoteId, AvailableQuote<Any>>;

pub(super) fn quote(all: &mut Quotes, name: &str, voice: Voice, when: &str) {
    let rule = QuoteRule {
        voice,
        nature: None,
        when: facts(when),
        unless: Vec::new(),
    };
    let available = AvailableQuote {
        rule,
        gaps: BTreeSet::new(),
        last_used: None,
    };
    let id = format!("quote:{name}").parse().unwrap();
    assert_eq!(all.insert(id, available), None);
}

fn of<'a>(all: &'a mut Quotes, name: &str) -> &'a mut AvailableQuote<Any> {
    all.get_mut(&format!("quote:{name}").parse().unwrap())
        .unwrap()
}

/// A portal that can introduce someone of each team.
pub(super) fn site() -> All {
    let mut all = portal("a");
    add(&mut all, "a", "i_won", Place::WinnerSays, "");
    add(&mut all, "a", "i_lost", Place::LoserSays, "");
    all
}

/// The introduction, the quote and who said it, such as `i_won best x`. Players
/// whose name starts with `l` lost.
fn said(excerpts: &All, quotes: &Quotes, lines: &[(&str, &str)], about: &Match) -> String {
    said_after(0, excerpts, quotes, lines, about)
}

pub(super) fn said_after(
    seed: u64,
    excerpts: &All,
    quotes: &Quotes,
    lines: &[(&str, &str)],
    about: &Match,
) -> String {
    let lines: Vec<_> = lines
        .iter()
        .map(|(name, own)| (storyline(name), facts(own)))
        .collect();
    let words = Words { excerpts, quotes };
    let mut random = ChaCha8Rng::seed_from_u64(seed);
    let draft = compose(words, &lines, about, Tone::Any, &mut random).unwrap();
    let told = draft.passages.iter().filter_map(|one| {
        let said = one.said.as_ref()?;
        let all = format!("{} {} {}", one.excerpt, said.quote, said.speaker);
        Some(
            ["excerpt:", "quote:", "player:"]
                .iter()
                .fold(all, |text, kind| text.replace(kind, "")),
        )
    });
    told.collect::<Vec<_>>().join(", ")
}

// spec: PRES-007
#[test]
fn a_quote_is_true() {
    let mut quotes = Quotes::new();
    quote(&mut quotes, "sweep", Voice::Winner, "Sweep");
    quote(&mut quotes, "star", Voice::Player, "IsStar Best");
    let players = [("x", "Best"), ("y", "IsStar")];
    assert_eq!(said(&site(), &quotes, &[], &about("", &players)), "");
    let sweep = about("Sweep", &[("x", "")]);
    assert_eq!(said(&site(), &quotes, &[], &sweep), "i_won sweep x");
    let star = about("", &[("x", "Best IsStar"), ("y", "")]);
    assert_eq!(said(&site(), &quotes, &[], &star), "i_won star x");

    of(&mut quotes, "star").rule.unless = facts("GreatDay");
    let great = about("", &[("x", "Best IsStar GreatDay")]);
    assert_eq!(said(&site(), &quotes, &[], &great), "");
    of(&mut quotes, "sweep").gaps = [Gap::name("winner_next"), Gap::SPEAKER].into();
    assert_eq!(said(&site(), &quotes, &[], &sweep), "i_won sweep x");
    let unknown = Match {
        unknown: Some(Gap::name("winner_next")),
        ..sweep
    };
    assert_eq!(said(&site(), &quotes, &[], &unknown), "");
}

// spec: PRES-004
#[test]
fn nobody_explains_their_own_bad_game() {
    let mut quotes = Quotes::new();
    quote(&mut quotes, "sorry", Voice::Loser, "");
    let lines = [("fell", "BadDay")];
    let mut site = site();
    add(&mut site, "a", "t_fell", Place::Title, "=fell");
    let two = about("", &[("l_star", "BadDay"), ("l_other", "")]);
    for seed in 0..8 {
        let found = said_after(seed, &site, &quotes, &lines, &two);
        assert_eq!(found, "i_lost sorry l_other");
    }
    let alone = about("", &[("l_star", "BadDay")]);
    assert_eq!(said(&site, &quotes, &lines, &alone), "");
}

#[test]
fn a_voice_says_who_speaks() {
    let players = [("best", "Best"), ("w", ""), ("l_best", ""), ("l", "")];
    let one = about("", &players);
    let speakers = |voice, when| {
        let mut quotes = Quotes::new();
        quote(&mut quotes, "q", voice, when);
        let all = (0..32).map(|seed| said_after(seed, &site(), &quotes, &[], &one));
        all.collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>()
    };
    assert_eq!(speakers(Voice::Winner, ""), ["i_won q best", "i_won q w"]);
    assert_eq!(speakers(Voice::Teammate, "Best"), ["i_won q w"]);
    assert_eq!(speakers(Voice::Player, "Best"), ["i_won q best"]);
    // An article about a normal win asks the winner.
    assert_eq!(speakers(Voice::Loser, ""), [""]);
}

#[test]
fn the_side_of_the_article_speaks() {
    let mut quotes = Quotes::new();
    quote(&mut quotes, "won", Voice::Winner, "");
    quote(&mut quotes, "lost", Voice::Loser, "");
    let mut site = site();
    add(&mut site, "a", "t_line", Place::Title, "=line");
    let with = |fact: &str, own: &str| {
        let match_of = about(fact, &[("w", ""), ("l_great", own), ("l", "")]);
        let lead = [("line", if fact.is_empty() { own } else { fact })];
        let found = said(&site, &quotes, &lead, &match_of);
        found.split(' ').next().unwrap().to_owned()
    };
    assert_eq!(with("Upset", ""), "i_won");
    // Someone of the losing team was the story.
    assert_eq!(with("", "GreatDay"), "i_lost");
}

#[test]
fn a_quote_about_the_story_comes_first() {
    let mut quotes = Quotes::new();
    quote(&mut quotes, "any", Voice::Winner, "");
    quote(&mut quotes, "sweep", Voice::Winner, "Sweep");
    quote(&mut quotes, "upset", Voice::Winner, "Upset");
    quote(&mut quotes, "more", Voice::Winner, "Upset Sweep");
    of(&mut quotes, "upset").last_used = Some(9);
    let mut site = site();
    add(&mut site, "a", "t_line", Place::Title, "=line");
    let one = about("Upset Sweep", &[("w", "")]);
    for seed in 0..8 {
        let found = said_after(seed, &site, &quotes, &[("line", "Upset")], &one);
        assert_eq!(found, "i_won upset w");
    }
    // Without a story, they take turns.
    of(&mut quotes, "any").last_used = Some(3);
    of(&mut quotes, "more").last_used = Some(2);
    of(&mut quotes, "sweep").last_used = Some(1);
    site.remove(&id("t_line"));
    assert_eq!(said(&site, &quotes, &[], &one), "i_won sweep w");
}

#[test]
fn some_quotes_need_a_nature() {
    let mut quotes = Quotes::new();
    quote(&mut quotes, "humble", Voice::Winner, "");
    of(&mut quotes, "humble").rule.nature = Some(Description::Modest);
    let mut one = about("", &[("w", ""), ("modest", "")]);
    assert_eq!(said(&site(), &quotes, &[], &one), "");
    one.natures = vec![("player:modest".parse().unwrap(), Description::Modest)];
    for seed in 0..8 {
        let found = said_after(seed, &site(), &quotes, &[], &one);
        assert_eq!(found, "i_won humble modest");
    }
}

#[test]
fn a_quote_needs_an_introduction() {
    let mut quotes = Quotes::new();
    quote(&mut quotes, "mate", Voice::Teammate, "Best");
    quote(&mut quotes, "own", Voice::Player, "Best");
    let one = about("", &[("best", "Best"), ("w", "")]);
    assert_eq!(said(&portal("a"), &quotes, &[], &one), "");

    // One that names the player is only for a teammate.
    let mut site = portal("a");
    add(&mut site, "a", "i_mate", Place::WinnerSays, "");
    site.get_mut(&id("i_mate")).unwrap().gaps = [Gap::PLAYER, Gap::SPEAKER].into();
    of(&mut quotes, "own").last_used = Some(1);
    assert_eq!(said(&site, &quotes, &[], &one), "i_mate mate w");
    of(&mut quotes, "mate").last_used = Some(2);
    assert_eq!(said(&site, &quotes, &[], &one), "");
}

#[test]
fn the_quote_comes_before_what_comes_next() {
    let mut quotes = Quotes::new();
    quote(&mut quotes, "any", Voice::Winner, "");
    let mut site = site();
    add(&mut site, "a", "d_sweep", Place::Detail, "Sweep");
    add(&mut site, "a", "n_any", Place::Next, "");
    let words = Words {
        excerpts: &site,
        quotes: &quotes,
    };
    let one = about("Sweep", &[("w", "")]);
    let mut random = ChaCha8Rng::seed_from_u64(1);
    let draft = compose(words, &[], &one, Tone::Any, &mut random).unwrap();
    assert_eq!(names(&draft), "t_a s_a r_a d_sweep i_won n_any");
}

#[test]
fn an_introduction_names_only_what_is_known() {
    let mut quotes = Quotes::new();
    quote(&mut quotes, "any", Voice::Winner, "");
    let mut site = site();
    site.get_mut(&id("i_won")).unwrap().gaps = [Gap::SPEAKER, Gap::SPEAKER_ROLE].into();
    let without = |gap| Match {
        unknown: Some(gap),
        ..about("", &[("w", "")])
    };
    assert_eq!(said(&site, &quotes, &[], &without(Gap::ROLE)), "");
    // Whoever speaks is always known, and so is a role that the match knows.
    for gap in [Gap::SPEAKER, Gap::SPEAKER_ROLE] {
        assert_eq!(said(&site, &quotes, &[], &without(gap)), "i_won any w");
    }
}
