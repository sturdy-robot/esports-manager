// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the news remembers after a match with trash talk before it.

use std::collections::BTreeMap;

use domain::{Moment, Reaction, TeamId};

use super::*;
use crate::{AboutTaunt, KeptTaunt, MatchId};

type Values = BTreeMap<String, Value>;

/// Someone who provoked a rival two days ago, before this match.
fn said(of_match: MatchId, talker: (&str, &str), rival: (&str, &str)) -> KeptTaunt {
    let side = |(player, team): (&str, &str)| {
        let team: TeamId = format!("team:{team}").parse().unwrap();
        (format!("player:{player}").parse().unwrap(), team)
    };
    KeptTaunt {
        article: 1,
        day: "2027-01-21".parse().unwrap(),
        about: AboutTaunt {
            of_match,
            moment: Moment::BeforeMatch,
            talker: side(talker),
            rival: side(rival),
            is_about_team: false,
            is_talker_second: false,
            reaction: Reaction::Unmoved,
        },
        said: "quote:easy".parse().unwrap(),
        response: None,
    }
}

/// Davi of the weak team, or Ana of ours, provoked the other one before today.
fn davi_talked() -> KeptTaunt {
    said(id("cup", 9), ("davi", "weak"), ("ana", "us"))
}

fn ana_talked() -> KeptTaunt {
    said(id("cup", 9), ("ana", "us"), ("davi", "weak"))
}

/// Our match, which our team won.
fn our_win() -> DayResult {
    let mut one = result("us", "weak", (1, 0), 600);
    one.games = GameRecords::Moba(vec![game()]);
    one
}

/// What a paragraph about this fact names, if it is in the article.
fn paragraph(taunts: Vec<KeptTaunt>, name: &str, result: &DayResult) -> Option<Values> {
    let gaps = [Gap::PLAYER, Gap::TARGET_ROLE, Gap::SAID];
    paragraph_with(&gaps, taunts, name, result)
}

fn paragraph_with(
    gaps: &[Gap],
    taunts: Vec<KeptTaunt>,
    name: &str,
    result: &DayResult,
) -> Option<Values> {
    let mut save = save(&[]);
    save.content = crate::test_world::content([
        ("player:ana", player("Ana", "2006-03-14", "team:us", 70)),
        ("player:davi", player("Davi", "2006-03-14", "team:weak", 70)),
    ]);
    save.taunts = taunts;
    let of = rule(Place::Detail, Subject::Facts(vec![fact(name)]));
    add(&mut save.news, "words", of, gaps);
    let articles = written(&mut save, from_ref(result));
    let words = "excerpt:words".parse().unwrap();
    let mut excerpts = of_match(&articles[0]).excerpts.iter();
    Some(excerpts.find(|one| one.id == words)?.values.clone())
}

fn names_of(talked: &str, target: &str) -> Values {
    let player = |name: &str| Value::Player(format!("player:{name}").parse().unwrap());
    let values = [
        ("player", player(talked)),
        ("said", Value::Said("quote:easy".parse().unwrap())),
        ("target", player(target)),
        ("target_role", Value::Role("role:mid".parse().unwrap())),
    ];
    values.map(|(gap, value)| (gap.to_owned(), value)).into()
}

// spec: PRES-020
#[test]
fn the_news_brings_back_the_exact_words() {
    let told = |taunt: KeptTaunt, name| paragraph(vec![taunt], name, &our_win());
    assert_eq!(
        told(ana_talked(), "WinnerTalked"),
        Some(names_of("ana", "davi"))
    );
    assert_eq!(
        told(davi_talked(), "LoserTalked"),
        Some(names_of("davi", "ana"))
    );
    assert_eq!(
        told(davi_talked(), "AnsweredBack"),
        Some(names_of("ana", "davi"))
    );
    for (taunt, name) in [
        (ana_talked(), "LoserTalked"),
        (ana_talked(), "AnsweredBack"),
        (davi_talked(), "WinnerTalked"),
    ] {
        assert_eq!(told(taunt, name), None, "{name}");
    }
}

#[test]
fn a_rival_is_named_only_with_their_role() {
    let gaps = [Gap::PLAYER, Gap::SAID];
    let told = paragraph_with(&gaps, vec![ana_talked()], "WinnerTalked", &our_win());
    let gaps = told.unwrap().into_keys().collect::<Vec<_>>();
    assert_eq!(gaps, ["player", "said"]);
}

// spec: PRES-020
#[test]
fn words_about_another_match_stay_out() {
    let other = said(id("cup", 8), ("ana", "us"), ("davi", "weak"));
    let old = KeptTaunt {
        day: "2027-01-19".parse().unwrap(),
        ..ana_talked()
    };
    assert_eq!(
        paragraph(vec![other, old], "WinnerTalked", &our_win()),
        None
    );
}

// spec: PRES-020
#[test]
fn words_from_after_a_win_do_not_come_back() {
    let mut after = ana_talked();
    after.about.moment = Moment::AfterWin;
    assert_eq!(paragraph(vec![after], "WinnerTalked", &our_win()), None);
}

#[test]
fn someone_who_talked_first_is_remembered_for_it() {
    let both = || {
        vec![
            ana_talked(),
            said(id("cup", 9), ("davi", "weak"), ("ana", "us")),
        ]
    };
    let mut other_order = both();
    other_order.reverse();
    for taunts in [both(), other_order] {
        let told = paragraph(taunts, "WinnerTalked", &our_win());
        assert_eq!(told, Some(names_of("ana", "davi")));
    }
}

// spec: PRES-004
#[test]
fn someone_who_talked_is_asked_even_after_a_bad_match() {
    let mut save = save(&[]);
    let mut one = our_win();
    let GameRecords::Moba(games) = &mut one.games;
    for player in &mut games[0].teams.1.players {
        player.mark = Mark::Terrible;
    }
    let quote = AvailableQuote {
        rule: QuoteRule {
            voice: Voice::Player,
            nature: None,
            when: vec![fact("LoserTalked")],
            unless: Vec::new(),
        },
        gaps: BTreeSet::new(),
        last_used: None,
    };
    save.news.quotes = [("quote:sorry".parse().unwrap(), quote)].into();
    add(
        &mut save.news,
        "i_lost",
        rule(Place::LoserSays, Subject::Any),
        &[Gap::SPEAKER],
    );
    let soon: StorylineId = "storyline:soon".parse().unwrap();
    let storyline = Storyline::new(Size::Historic, vec![fact("LoserTalked")], BTreeSet::new());
    save.news
        .storylines
        .insert(soon.clone(), storyline.unwrap());
    add(
        &mut save.news,
        "soon",
        rule(Place::Title, Subject::Storyline(soon)),
        &[],
    );
    let speaker = |save: &mut OneTeam| {
        let article = written(save, from_ref(&one)).remove(0);
        let mut excerpts = of_match(&article).excerpts.clone().into_iter();
        let said = excerpts.find(|one| one.said.is_some())?;
        said.values.get("speaker").cloned()
    };
    assert_eq!(speaker(&mut save), None);
    save.taunts = vec![davi_talked()];
    let davi = Value::Player("player:davi".parse().unwrap());
    assert_eq!(speaker(&mut save), Some(davi));
}

// spec: NEWS-030
#[test]
fn a_match_with_trash_talk_before_it_gets_an_article() {
    let mut expected = result("strong", "weak", (1, 0), 900);
    expected.due.id = id("cup", 8);
    let upset = result("weak", "strong", (1, 0), 300);
    let mut ordinary = result("strong", "weak", (1, 0), 700);
    ordinary.due.id = id("cup", 7);
    let day = [expected, upset, ordinary];
    let mut save = save(&[]);
    assert_eq!(told(&mut save, &day).len(), 1);
    save.taunts = vec![said(id("cup", 8), ("davi", "weak"), ("bia", "strong"))];
    let two = written(&mut save, &day);
    let winners = two.iter().map(|one| of_match(one).about.winner.to_string());
    assert_eq!(winners.collect::<Vec<_>>(), ["team:strong", "team:weak"]);
    // The most surprising one can be the one with trash talk.
    save.taunts = vec![said(id("cup", 9), ("davi", "weak"), ("bia", "strong"))];
    assert_eq!(told(&mut save, &day), ["upset"]);
}
