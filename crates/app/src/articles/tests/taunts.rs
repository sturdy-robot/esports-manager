// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::Reaction;

use super::quotes::plain;
use super::*;
use crate::test_world::career::id;
use crate::{AboutTaunt, TauntArticle, article_pictures};

/// What Ana says. The title has its first word.
fn provocation(quote: &[(&str, &str)]) -> Quote<NewsFact> {
    let short = quote.iter().map(|(code, text)| {
        let first = text.split(' ').next().unwrap();
        (locale(code), ShortQuote::new(first).unwrap())
    });
    Quote {
        rule: QuoteRule {
            voice: Voice::Talker,
            nature: None,
            when: Vec::new(),
            unless: Vec::new(),
        },
        texts: excerpt(quote).texts,
        short: Some(Keyed::new(short.collect()).unwrap()),
    }
}

/// Ana provokes Bia before a match.
pub(super) fn with_taunt(quote: &[(&str, &str)], is_talker_second: bool) -> OneTeam {
    let mut save = save(1);
    let people = &mut save.content.players;
    for (name, team) in [("Ana", "team:strong"), ("Bia", "team:us")] {
        let id = format!("player:{}", name.to_lowercase()).parse().unwrap();
        people.insert(id, player(name, "2006-03-14", team, 70));
    }
    for (name, english, portuguese) in [
        ("said", "{$speaker}: {$said}", "{$speaker}: {$said}"),
        ("day", "On {$weekday}", "{No|Na $weekday}"),
        (
            "talks",
            "{$speaker}:",
            "{$speaker}, {$target: o|a} {$target_role}:",
        ),
    ] {
        write(&mut save, name, &[("en", english), ("pt-BR", portuguese)]);
    }
    let (news, kept) = &mut save.archive;
    let quote_id: QuoteId = "quote:easy".parse().unwrap();
    news.quotes = [(quote_id.clone(), provocation(quote))].into();
    let player = |name: &str| format!("player:{name}").parse().unwrap();
    let speaker = ("speaker", Value::Player(player("ana")));
    let said = ("said", Value::Said(quote_id.clone()));
    let sunday = "2027-01-24".parse::<domain::Date>().unwrap().weekday();
    let role = ("target_role", Value::Role("role:mid".parse().unwrap()));
    let target = ("target", Value::Player(player("bia")));
    kept[0].article.content = ArticleContent::Taunt(TauntArticle {
        about: AboutTaunt {
            of_match: id("cup", 1),
            moment: domain::Moment::BeforeMatch,
            talker: (player("ana"), "team:strong".parse().unwrap()),
            rival: (player("bia"), "team:us".parse().unwrap()),
            is_about_team: false,
            is_talker_second,
            reaction: Reaction::Unmoved,
        },
        excerpts: vec![
            used("said", &[speaker.clone(), said]),
            used("day", &[("weekday", Value::Weekday(sunday))]),
            UsedExcerpt {
                said: Some(UsedQuote {
                    id: quote_id,
                    pick: 1,
                }),
                ..used("talks", &[speaker, role, target])
            },
        ],
    });
    save
}

pub(super) const BOTH: [(&str, &str); 2] =
    [("en", "Easy, {$target}."), ("pt-BR", "Fácil, {$target}.")];

#[test]
fn trash_talk_is_an_article_with_both_players() {
    let faces = |is_talker_second| {
        let mut save = with_taunt(&BOTH, is_talker_second);
        let card = article(&mut save, 1, "en").unwrap().unwrap().card;
        assert_eq!(card.result, None);
        assert!(!card.is_mirrored);
        let rivals = card.rivals.unwrap();
        let faces = [rivals.first, rivals.second];
        let names = faces.map(|face| (face.player.nickname, face.team.id));
        (names, card.drawing.unwrap())
    };
    let (ana, bia) = (("Ana", "team:strong"), ("Bia", "team:us"));
    let named = |one: [(&str, &str); 2]| one.map(|(name, team)| (name.to_owned(), team.to_owned()));
    let red = "#ff0000 #8a94a0 #ff0000".to_owned();
    assert_eq!(faces(false), (named([ana, bia]), red));
    // The match lists the talker's team second, so its colour is on the right too.
    let red = "#8a94a0 #ff0000 #8a94a0".to_owned();
    assert_eq!(faces(true), (named([bia, ana]), red));
}

#[test]
fn a_title_has_a_few_words_of_the_quote() {
    let mut save = with_taunt(&BOTH, false);
    let mut told = |language: &str| {
        let page = article(&mut save, 1, language).unwrap().unwrap();
        let body = page.body.first().unwrap();
        let quote = plain(body.quote.as_deref().unwrap());
        let ArticlePage { card, .. } = &page;
        let (headline, summary) = (card.headline.clone(), card.summary.clone());
        (headline, summary, plain(&body.words), quote)
    };
    let all = |all: [&str; 4]| <(String, String, String, String)>::from(all.map(str::to_owned));
    assert_eq!(
        told("en"),
        all(["Ana: “Easy,”", "On Sunday", "Ana:", "Easy, Bia."])
    );
    assert_eq!(
        told("pt-BR"),
        all([
            "Ana: “Fácil,”",
            "No domingo",
            "Ana, o mid laner:",
            "Fácil, Bia."
        ])
    );
}

#[test]
fn trash_talk_needs_the_language_of_its_quotes() {
    let mut save = with_taunt(&BOTH[1..], false);
    let page = article(&mut save, 1, "en").unwrap().unwrap();
    assert_eq!(page.card.headline, "Ana: “Fácil,”");
    assert!(page.body[0].quote.is_some());
}

#[test]
fn trash_talk_has_the_pictures_of_both_teams() {
    let mut save = with_taunt(&BOTH, false);
    let image = || crate::Image {
        format: crate::ImageFormat::Png,
        bytes: vec![1],
    };
    save.pictures = [("player:bia".parse().unwrap(), image())].into();
    save.rival_pictures = [("player:ana".parse().unwrap(), image())].into();
    let pictures = article_pictures(&mut save, 1).unwrap();
    assert_eq!(
        pictures.keys().collect::<Vec<_>>(),
        ["player:ana", "player:bia"]
    );
}
