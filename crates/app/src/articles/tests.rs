// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{
    Colour, Excerpt, ExcerptId, Keyed, Locale, Name, NewsKind, Person, Place, PlayerId, Portal,
    PortalId, Pronouns, Rule, Scene, SceneId, Story, StoryId, StoryText, Subject, Template,
    WordGender,
};

use super::{ArticlePage, ArticleResult, ArticleSide, NewsArchive, Word, article, articles};
use crate::save::fake::OneTeam;
use crate::test_world::played_cup::{self, TEAMS};
use crate::test_world::{content, cup, player};
use crate::{
    AboutMatch, Article, ArticleContent, BrokenSave, KeptArticle, MatchArticle, NewsFact, Svg,
    UsedExcerpt, Value,
};

impl NewsArchive for OneTeam {
    fn articles(
        &mut self,
        portal: Option<&PortalId>,
        most: u32,
    ) -> Result<Vec<KeptArticle>, BrokenSave> {
        let (_, articles) = &self.archive;
        let newest = articles
            .iter()
            .rev()
            .filter(|one| portal.is_none_or(|portal| *portal == one.article.portal));
        let most = usize::try_from(most).unwrap();
        Ok(newest.take(most).cloned().collect())
    }

    fn article(&mut self, number: u32) -> Result<Option<KeptArticle>, BrokenSave> {
        let (_, articles) = &self.archive;
        Ok(articles.iter().find(|one| one.number == number).cloned())
    }

    fn excerpt(&mut self, id: &ExcerptId) -> Result<Keyed<Template, Locale>, BrokenSave> {
        Ok(self.archive.0.excerpts[id].texts.clone())
    }

    fn player(&mut self, id: &PlayerId) -> Result<Person, BrokenSave> {
        Ok(self.content.players[id].person.clone())
    }

    fn story(&mut self, id: &StoryId) -> Result<Story, BrokenSave> {
        Ok(self.archive.0.stories[id].clone())
    }

    fn portal(&mut self, id: &PortalId) -> Result<(Name, Option<Svg>), BrokenSave> {
        let (news, _) = &self.archive;
        let logo = news.portal_logos.get(id).cloned();
        Ok((news.portals[id].name.clone(), logo))
    }

    fn drawing(&mut self, id: &SceneId) -> Result<Svg, BrokenSave> {
        Ok(self.archive.0.scenes[id].1.clone())
    }
}

fn locale(code: &str) -> Locale {
    Locale::new(code).unwrap()
}

fn template(text: &str) -> Template {
    Template::new(text, &NewsFact::every_gap()).unwrap()
}

/// An excerpt in these languages. Its rule no longer matters in an article.
fn excerpt(texts: &[(&str, &str)]) -> Excerpt<NewsFact> {
    let texts = texts
        .iter()
        .map(|(code, text)| (locale(code), template(text)));
    Excerpt {
        rule: Rule {
            portal: "portal:results".parse().unwrap(),
            place: Place::Title,
            subject: Subject::Any,
            unless: Vec::new(),
            side: None,
            is_harsh: false,
        },
        texts: Keyed::new(texts.collect()).unwrap(),
    }
}

fn joke() -> Story {
    let text = |headline| StoryText {
        headline: template(headline),
        summary: template("x"),
        body: vec![template("x"), template("y")],
    };
    let texts = vec![
        (locale("ko"), text("ko")),
        (locale("en"), text("Bush is safe")),
    ];
    Story {
        portal: "portal:jokes".parse().unwrap(),
        texts: Keyed::new(texts).unwrap(),
    }
}

/// What the article about the match is made of.
const WORDS: [(&str, &str, &str); 4] = [
    ("title", "{$winner} {$score} {$loser}", "{$winner} venceu"),
    ("summary", "{$streak} in {$league}", "x"),
    (
        "result",
        "So {$winner} beat {$loser} {$score} in {$league}.",
        "x",
    ),
    (
        "player",
        "{$player} had {$kda}.",
        "{$player: O|A} {$role} {$player} fez {$kda}.",
    ),
];

/// Two portals, an article about a streak and a joke, each with its drawing. The
/// news told them this often, in turns.
fn save(articles: u32) -> OneTeam {
    let mut save = played_cup::save(cup(TEAMS), &[]);
    save.content = content([("player:bia", player("Bia", "2006-03-14", "team:us", 70))]);
    let strong = save.rivals.get_mut(&"team:strong".parse().unwrap());
    strong.unwrap().colour = Colour::new("#ff0000");
    let (news, kept) = &mut save.archive;
    let portal = |id: &str, name: &str, kind| {
        let portal = Portal {
            name: Name::new(name).unwrap(),
            writes: [kind].into(),
            region: None,
        };
        (id.parse().unwrap(), portal)
    };
    news.portals = [
        portal("portal:results", "Results", NewsKind::Results),
        portal("portal:jokes", "Jokes", NewsKind::Satire),
    ]
    .into();
    let logo = Svg("<svg/>".to_owned());
    news.portal_logos = [("portal:results".parse().unwrap(), logo)].into();
    let drawing = || Svg("var(--a) var(--b) var(--a)".to_owned());
    let scene = |kind| Scene {
        kind,
        when: Vec::new(),
    };
    news.scenes = [
        ("scene:arena", scene(NewsKind::Results)),
        ("scene:bush", scene(NewsKind::Satire)),
    ]
    .map(|(id, scene)| (id.parse().unwrap(), (scene, drawing())))
    .into();
    news.excerpts = WORDS
        .map(|(name, english, portuguese)| {
            let id = format!("excerpt:{name}").parse().unwrap();
            (id, excerpt(&[("en", english), ("pt-BR", portuguese)]))
        })
        .into();
    news.stories = [("story:joke".parse().unwrap(), joke())].into();
    *kept = (1..=articles).map(one).collect();
    save
}

/// Changes the words of an excerpt.
fn write(save: &mut OneTeam, name: &str, texts: &[(&str, &str)]) {
    let id = format!("excerpt:{name}").parse().unwrap();
    save.archive.0.excerpts.insert(id, excerpt(texts));
}

fn used(name: &str, values: &[(&str, Value)]) -> UsedExcerpt {
    let values = values.iter().cloned();
    UsedExcerpt {
        id: format!("excerpt:{name}").parse().unwrap(),
        pick: 1,
        values: values.map(|(gap, value)| (gap.to_owned(), value)).collect(),
    }
}

/// An odd one is about a match.
fn one(number: u32) -> KeptArticle {
    let about = AboutMatch {
        tournament: "tournament:cup".parse().unwrap(),
        winner: "team:strong".parse().unwrap(),
        loser: "team:us".parse().unwrap(),
        games: (2, 1),
        // Every fourth article has the winner on the left.
        is_winner_second: number % 4 != 1,
    };
    let player = [
        ("player", Value::Player("player:bia".parse().unwrap())),
        ("kda", Value::Text("9/2/5".to_owned())),
        ("role", Value::Role("role:bot".parse().unwrap())),
    ];
    let (portal, scene, content) = if number % 2 == 1 {
        let article = MatchArticle {
            about,
            excerpts: vec![
                used("title", &[]),
                used("summary", &[("streak", Value::Number(4))]),
                used("result", &[]),
                used("player", &player),
            ],
            storyline: None,
        };
        let content = ArticleContent::Match(article);
        ("portal:results", "scene:arena", content)
    } else {
        let content = ArticleContent::Satire("story:joke".parse().unwrap());
        ("portal:jokes", "scene:bush", content)
    };
    let article = Article {
        day: "2027-01-23".parse().unwrap(),
        portal: portal.parse().unwrap(),
        scene: Some(scene.parse().unwrap()),
        content,
    };
    KeptArticle { number, article }
}

fn page(number: u32, language: &str) -> ArticlePage {
    article(&mut save(9), number, language).unwrap().unwrap()
}

#[test]
fn the_newest_articles_come_first() {
    let numbers = |kept, most| {
        let list = articles(&mut save(kept), "en", most).unwrap();
        let numbers: Vec<u32> = list.articles.iter().map(|card| card.number).collect();
        (numbers, list.has_more)
    };
    assert_eq!(numbers(0, 3), (vec![], false));
    assert_eq!(numbers(3, 3), (vec![3, 2, 1], false));
    assert_eq!(numbers(4, 3), (vec![4, 3, 2], true));
}

#[test]
fn a_card_says_what_happened() {
    let card = page(1, "en").card;
    assert_eq!((card.number, &*card.day), (1, "2027-01-23"));
    assert_eq!(card.portal.name, "Results");
    assert_eq!(card.portal.logo.as_deref(), Some("<svg/>"));
    assert_eq!(card.headline, "team:strong 2\u{2013}1 Us");
    assert_eq!(card.summary, "4 in Cup");
}

// spec: NEWS-008
#[test]
fn a_picture_has_the_sides_of_the_match() {
    let sides = |number| {
        let card = page(number, "en").card;
        let ArticleResult { first, second } = card.result.unwrap();
        let side = |side: ArticleSide| (side.team.id, side.won);
        (side(first), side(second), card.is_mirrored)
    };
    let (strong, us) = (("team:strong".to_owned(), 2), ("team:us".to_owned(), 1));
    assert_eq!(sides(1), (strong.clone(), us.clone(), false));
    // A drawing has the winner's side on its left.
    assert_eq!(sides(3), (us, strong, true));
    assert!(!page(2, "en").card.is_mirrored);
}

// spec: NEWS-008
#[test]
fn a_drawing_has_the_colours_of_its_teams() {
    let drawing = |number| page(number, "en").card.drawing.unwrap();
    // The winner comes first. Our team has no colour here.
    assert_eq!(drawing(1), "#ff0000 #8a94a0 #ff0000");
    assert_eq!(drawing(2), "#b4cf4a #e8b66b #b4cf4a");
    let mut save = save(1);
    let (_, kept) = &mut save.archive;
    kept[0].article.scene = None;
    let plain = article(&mut save, 1, "en").unwrap().unwrap().card;
    assert_eq!(plain.drawing, None);
}

#[test]
fn everyone_in_an_article_has_a_link() {
    let page = page(1, "en");
    assert_eq!(page.body.len(), 2);
    let words: Vec<(&str, &str)> = page
        .body
        .iter()
        .flatten()
        .map(|word| match word {
            Word::Text(text) => ("", &**text),
            Word::Team(team) => ("team", &*team.id),
            Word::Tournament(tournament) => ("tournament", &*tournament.id),
            Word::Player(player) => ("player", &*player.id),
        })
        .collect();
    let expected = [
        ("", "So "),
        ("team", "team:strong"),
        ("", " beat "),
        ("team", "team:us"),
        ("", " "),
        ("", "2\u{2013}1"),
        ("", " in "),
        ("tournament", "tournament:cup"),
        ("", "."),
        ("player", "player:bia"),
        ("", " had "),
        ("", "9/2/5"),
        ("", "."),
    ];
    assert_eq!(words, expected);
}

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
        page.body[1].iter().map(Word::text).collect::<String>()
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

// spec: NEWS-024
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

#[test]
fn more_of_the_same_portal_comes_beside_an_article() {
    let more = |number| {
        let more = page(number, "en").more;
        more.iter().map(|card| card.number).collect::<Vec<_>>()
    };
    assert_eq!(more(1), [9, 7, 5]);
    assert_eq!(more(7), [9, 5, 3]);
    assert_eq!(more(2), [8, 6, 4]);
    let only = article(&mut save(2), 2, "en").unwrap().unwrap();
    assert_eq!(only.more.len(), 0);
}

#[test]
fn an_unknown_article_is_nothing() {
    assert_eq!(article(&mut save(2), 3, "en"), Ok(None));
}
