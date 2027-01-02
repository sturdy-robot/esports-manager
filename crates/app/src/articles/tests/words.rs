// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn headline(save: &mut OneTeam, language: &str) -> String {
    article(save, 1, language).unwrap().unwrap().card.headline
}

// spec: NEWS-017
#[test]
fn words_follow_the_gender_of_a_name() {
    let mut save = save(1);
    let feminine = || {
        [(locale("pt-BR"), WordGender::Feminine)]
            .into_iter()
            .collect()
    };
    let strong = save.rivals.get_mut(&"team:strong".parse().unwrap());
    strong.unwrap().genders = feminine();
    let cup = "tournament:cup".parse().unwrap();
    save.tournaments.get_mut(&cup).unwrap().tournament.genders = feminine();
    let words = "{No|Na $league}, {o|a $winner} venceu {o|a $loser} {$winner: cansado|cansada}";
    write(&mut save, "title", &[("en", words), ("pt-BR", words)]);
    let in_portuguese = headline(&mut save, "pt-BR");
    assert_eq!(in_portuguese, "Na Cup, a team:strong venceu o Us cansada");
    // Nobody said the genders for English.
    let in_english = headline(&mut save, "en");
    assert_eq!(in_english, "No Cup, o team:strong venceu o Us cansado");
}

// spec: NEWS-017
#[test]
fn words_follow_how_people_refer_to_a_player() {
    let with = |pronouns| {
        let mut save = save(1);
        let bia = save.content.players.get_mut(&"player:bia".parse().unwrap());
        bia.unwrap().person.pronouns = pronouns;
        let page = article(&mut save, 1, "pt-BR").unwrap().unwrap();
        page.body[1]
            .words
            .iter()
            .map(Word::text)
            .collect::<String>()
    };
    assert_eq!(with(Pronouns::She), "A atiradora Bia fez 9/2/5.");
    assert_eq!(with(Pronouns::He), "O atirador Bia fez 9/2/5.");
    assert_eq!(with(Pronouns::They), "O atirador Bia fez 9/2/5.");
}

#[test]
fn a_name_can_end_its_sentence() {
    let mut save = save(1);
    let strong = save.rivals.get_mut(&"team:strong".parse().unwrap());
    strong.unwrap().name = Name::new("Boom!").unwrap();
    write(
        &mut save,
        "title",
        &[("en", "{$winner}. {$winner}, {$winner}")],
    );
    write(&mut save, "summary", &[("en", "{$league}.")]);
    let card = article(&mut save, 1, "en").unwrap().unwrap().card;
    assert_eq!(card.headline, "Boom! Boom!, Boom!");
    assert_eq!(card.summary, "Cup.");
}

// spec: NEWS-010
#[test]
fn an_article_keeps_its_words() {
    let mut save = save(1);
    write(&mut save, "title", &[("en", "They {won/took it} {$score}")]);
    let with = |save: &mut OneTeam, pick| {
        let ArticleContent::Match(about) = &mut save.archive.1[0].article.content else {
            panic!("it isn't about a match");
        };
        about.excerpts[0].pick = pick;
        headline(save, "en")
    };
    assert_eq!(with(&mut save, 0), "They won 2\u{2013}1");
    assert_eq!(with(&mut save, 1), "They took it 2\u{2013}1");
    assert_eq!(with(&mut save, 1), "They took it 2\u{2013}1");
}

#[test]
fn an_excerpt_can_name_another_team_and_a_place() {
    let mut save = save(1);
    let words = "{$winner_next} waits, {$loser} is {$loser_place}";
    write(&mut save, "title", &[("en", words)]);
    let ArticleContent::Match(about) = &mut save.archive.1[0].article.content else {
        panic!("it isn't about a match");
    };
    let values = [
        ("winner_next", Value::Team("team:weak".parse().unwrap())),
        ("loser_place", Value::Place(3)),
    ];
    about.excerpts[0] = used("title", &values);
    assert_eq!(headline(&mut save, "en"), "team:weak waits, Us is 3rd");
}

#[test]
fn an_article_says_an_eight() {
    let with = |words: &str, number, language| {
        let mut save = save(1);
        write(&mut save, "title", &[("en", words), ("pt-BR", words)]);
        let ArticleContent::Match(about) = &mut save.archive.1[0].article.content else {
            panic!("it isn't about a match");
        };
        about.excerpts[0] = used("title", &[("streak", Value::Number(number))]);
        headline(&mut save, language)
    };
    let run = |number| with("Us end a {$streak} match run", number, "en");
    assert_eq!(run(8), "Us end an 8 match run");
    assert_eq!(run(11_000), "Us end an 11,000 match run");
    assert_eq!(run(7), "Us end a 7 match run");
    assert_eq!(with("A {$streak} run", 18, "en"), "An 18 run");
    // Only a whole word is the article.
    assert_eq!(with("Plasma {$streak}", 8, "en"), "Plasma 8");
    assert_eq!(with("leva a {$streak}", 8, "pt-BR"), "leva a 8");
}

// spec: NEWS-015
#[test]
fn an_article_follows_the_language() {
    let headline = |language| page(1, language).card.headline;
    assert_eq!(headline("en"), "team:strong 2\u{2013}1 Us");
    assert_eq!(headline("pt-BR"), "team:strong venceu");
}

// spec: NEWS-016
#[test]
fn an_article_is_in_one_language() {
    let mut save = save(1);
    // A mod that is only in English.
    write(&mut save, "player", &[("en", "Nice, {$player}.")]);
    assert_eq!(headline(&mut save, "pt-BR"), "team:strong 2\u{2013}1 Us");
}

// spec: NEWS-016
#[test]
fn a_story_without_the_language_is_in_english() {
    for language in ["pt-BR", "en", "nonsense"] {
        let page = page(2, language);
        assert_eq!(page.card.headline, "Bush is safe");
        assert_eq!(page.body.len(), 2);
    }
}
