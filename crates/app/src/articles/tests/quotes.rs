// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// An article in which Ana introduces herself and talks about Bia.
fn with_quote(quote: &[(&str, &str)]) -> OneTeam {
    let mut save = save(1);
    let ana = player("Ana", "2006-03-14", "team:us", 70);
    let people = &mut save.content.players;
    people.insert("player:ana".parse().unwrap(), ana);
    let intro = "{$speaker: O|A} {$speaker_role} {$speaker}:";
    write(
        &mut save,
        "intro",
        &[("en", "{$speaker}:"), ("pt-BR", intro)],
    );
    let (news, kept) = &mut save.archive;
    let texts = excerpt(quote).texts;
    let rule = QuoteRule {
        voice: Voice::Teammate,
        nature: None,
        when: Vec::new(),
        unless: Vec::new(),
    };
    let id: QuoteId = "quote:best".parse().unwrap();
    let quote = Quote {
        rule,
        texts,
        short: None,
    };
    news.quotes = [(id.clone(), quote)].into();
    let ArticleContent::Match(article) = &mut kept[0].article.content else {
        panic!("{kept:?}");
    };
    let values = [
        ("speaker", Value::Player("player:ana".parse().unwrap())),
        ("speaker_role", Value::Role("role:mid".parse().unwrap())),
        ("player", Value::Player("player:bia".parse().unwrap())),
    ];
    let said = Some(UsedQuote { id, pick: 1 });
    article.excerpts.push(UsedExcerpt {
        said,
        ..used("intro", &values)
    });
    save
}

pub(super) fn plain(words: &[Word]) -> String {
    words.iter().map(Word::text).collect()
}

/// The last paragraph and its quote.
fn last(save: &mut OneTeam, language: &str) -> (String, Option<String>) {
    let page = article(save, 1, language).unwrap().unwrap();
    let last = page.body.last().unwrap();
    (plain(&last.words), last.quote.as_deref().map(plain))
}

const BOTH: [(&str, &str); 2] = [
    ("en", "{$player} {was/played} great."),
    ("pt-BR", "{$player} {foi/jogou} bem contra {o|a $winner}."),
];

// spec: PRES-017
#[test]
fn a_quote_comes_after_the_words_that_introduce_it() {
    let mut save = with_quote(&BOTH);
    let quoted = |text: &str| Some(text.to_owned());
    assert_eq!(
        last(&mut save, "en"),
        ("Ana:".to_owned(), quoted("Bia played great."))
    );
    let of_bia = save.content.players.get_mut(&"player:bia".parse().unwrap());
    // Each role follows its own player.
    of_bia.unwrap().person.pronouns = Pronouns::She;
    let (intro, quote) = last(&mut save, "pt-BR");
    assert_eq!(intro, "O mid laner Ana:");
    assert_eq!(quote, quoted("Bia jogou bem contra o team:strong."));
    let page = article(&mut save, 1, "pt-BR").unwrap().unwrap();
    assert_eq!(plain(&page.body[1].words), "A atiradora Bia fez 9/2/5.");
    assert!(
        page.body
            .iter()
            .rev()
            .skip(1)
            .all(|one| one.quote.is_none())
    );
}

#[test]
fn a_quote_in_another_language_stays_out() {
    let mut save = with_quote(&BOTH[1..]);
    let in_portuguese = article(&mut save, 1, "pt-BR").unwrap().unwrap();
    assert_eq!(in_portuguese.body.len(), 3);
    // The article keeps its language, and nobody is introduced for nothing.
    let in_english = article(&mut save, 1, "en").unwrap().unwrap();
    assert_eq!(in_english.body.len(), 2);
    assert!(in_english.body.iter().all(|one| one.quote.is_none()));
}

// spec: PRES-020
#[test]
fn words_from_before_the_match_are_quoted() {
    let shown = |words: &[(&str, &str)], language: &str| {
        let mut save = with_quote(&BOTH);
        let short = words.iter().map(|(code, text)| {
            let code = Locale::new(code).unwrap();
            (code, domain::ShortQuote::new(text).unwrap())
        });
        let (news, kept) = &mut save.archive;
        let best = news.quotes.values_mut().next().unwrap();
        best.short = Some(Keyed::new(short.collect()).unwrap());
        let ArticleContent::Match(article) = &mut kept[0].article.content else {
            panic!("no match");
        };
        let said = ("said", Value::Said("quote:best".parse().unwrap()));
        let player = ("player", Value::Player("player:ana".parse().unwrap()));
        article.excerpts.push(used("words", &[said, player]));
        let both = [
            ("en", "{$player} said {$said}."),
            ("pt-BR", "{$player} disse {$said}."),
        ];
        write(&mut save, "words", &both);
        last(&mut save, language).0
    };
    let easy = [("en", "I win"), ("pt-BR", "Eu ganho")];
    assert_eq!(shown(&easy, "pt-BR"), "Ana disse “Eu ganho”.");
    assert_eq!(shown(&easy, "en"), "Ana said “I win”.");
    // Someone's own words are better than none.
    assert_eq!(shown(&easy[1..], "en"), "Ana said “Eu ganho”.");
}
