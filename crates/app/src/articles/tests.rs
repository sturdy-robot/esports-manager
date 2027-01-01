// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{
    Colour, Fill, Keyed, Locale, MatchEvent, Name, NewsKind, Occasion, Portal, PortalId, Scene,
    SceneId, Story, StoryId, StoryText, Template, WordGender,
};

use super::{ArticlePage, ArticleResult, ArticleSide, NewsArchive, Word, article, articles};
use crate::save::fake::OneTeam;
use crate::test_world::cup;
use crate::test_world::played_cup::{self, TEAMS};
use crate::{AboutMatch, Article, BrokenSave, KeptArticle, Svg};

impl NewsArchive for OneTeam {
    fn articles(
        &mut self,
        portal: Option<&PortalId>,
        most: u32,
    ) -> Result<Vec<KeptArticle>, BrokenSave> {
        let (news, articles) = &self.archive;
        let newest = articles.iter().rev().filter(|one| {
            let story = &news.stories[&one.article.story];
            portal.is_none_or(|portal| *portal == story.portal)
        });
        let most = usize::try_from(most).unwrap();
        Ok(newest.take(most).cloned().collect())
    }

    fn article(&mut self, number: u32) -> Result<Option<KeptArticle>, BrokenSave> {
        let (_, articles) = &self.archive;
        Ok(articles.iter().find(|one| one.number == number).cloned())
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

fn text(words: [&str; 3]) -> StoryText {
    let [headline, summary, body] = words.map(|text| Template::new(text, &Fill::ALL).unwrap());
    StoryText {
        headline,
        summary,
        body: vec![body.clone(), body],
    }
}

fn story(portal: &str, when: Occasion, texts: &[(&str, [&str; 3])]) -> Story {
    let texts = texts
        .iter()
        .map(|(code, words)| (Locale::new(code).unwrap(), text(*words)));
    Story {
        portal: portal.parse().unwrap(),
        when,
        texts: Keyed::new(texts.collect()).unwrap(),
    }
}

/// Two portals, a story about a streak and a joke, each with its drawing. The
/// news told them this often, in turns.
fn save(articles: u32) -> OneTeam {
    let mut save = played_cup::save(cup(TEAMS), &[]);
    let strong = save.rivals.get_mut(&"team:strong".parse().unwrap());
    strong.unwrap().colour = Colour::new("#ff0000");
    let (news, kept) = &mut save.archive;
    let portal = |id: &str, name: &str, kind| {
        let portal = Portal {
            name: Name::new(name).unwrap(),
            writes: [kind].into(),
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
    news.scenes = [
        ("scene:arena", Scene::Of(NewsKind::Results)),
        ("scene:bush", Scene::Of(NewsKind::Satire)),
    ]
    .map(|(id, scene)| (id.parse().unwrap(), (scene, drawing())))
    .into();
    let streak = Occasion::Match {
        event: MatchEvent::WinningStreak,
        is_harsh: false,
    };
    let english = [
        "{$winner} {$score} {$loser}",
        "{$streak} in {$league}",
        "So {$winner} beat {$loser} {$score} in {$league}.",
    ];
    let portuguese = ["{$winner} venceu", "x", "x"];
    let told = [("en", english), ("pt-BR", portuguese)];
    let joke = [("ko", ["ko", "x", "x"]), ("en", ["Bush is safe", "x", "x"])];
    news.stories = [
        ("story:streak", story("portal:results", streak, &told)),
        (
            "story:joke",
            story("portal:jokes", Occasion::Anytime, &joke),
        ),
    ]
    .map(|(id, story)| (id.parse().unwrap(), story))
    .into();
    *kept = (1..=articles).map(one).collect();
    save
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
        streak: Some(4),
    };
    let (story, scene, about) = if number % 2 == 1 {
        ("story:streak", "scene:arena", Some(about))
    } else {
        ("story:joke", "scene:bush", None)
    };
    let article = Article {
        day: "2027-01-23".parse().unwrap(),
        story: story.parse().unwrap(),
        scene: Some(scene.parse().unwrap()),
        about,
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
    kept_without_match(&mut save);
    let odd = article(&mut save, 1, "en").unwrap().unwrap().card;
    assert_eq!(odd.drawing.as_deref(), Some("#8a94a0 #8a94a0 #8a94a0"));
    assert_eq!((&*odd.headline, odd.result), ("  ", None));
}

/// A story about a match that doesn't say which. No save has this.
fn kept_without_match(save: &mut OneTeam) {
    let article = &mut save.archive.1[0].article;
    article.scene = Some("scene:arena".parse().unwrap());
    article.about = None;
}

#[test]
fn teams_and_leagues_in_an_article_are_links() {
    let page = page(1, "en");
    assert_eq!(page.body.len(), 2);
    let words: Vec<(&str, &str)> = page.body[0]
        .iter()
        .map(|word| match word {
            Word::Text(text) => ("", &**text),
            Word::Team(team) => ("team", &*team.id),
            Word::Tournament(tournament) => ("tournament", &*tournament.id),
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
    ];
    assert_eq!(words, expected);
}

// spec: NEWS-017
#[test]
fn words_follow_the_gender_of_a_name() {
    let mut save = save(1);
    let feminine = || {
        [(Locale::new("pt-BR").unwrap(), WordGender::Feminine)]
            .into_iter()
            .collect()
    };
    let strong = save.rivals.get_mut(&"team:strong".parse().unwrap());
    strong.unwrap().genders = feminine();
    let cup = "tournament:cup".parse().unwrap();
    save.tournaments.get_mut(&cup).unwrap().tournament.genders = feminine();
    let when = save.archive.0.stories[&"story:streak".parse().unwrap()].when;
    let words = [
        "{O|A $winner} venceu {o|a $loser}",
        "{No|Na $league}, {$winner: cansado|cansada}",
        "x",
    ];
    let id: StoryId = "story:streak".parse().unwrap();
    let mut headline = |languages: [&str; 2], wanted| {
        let told = languages.map(|code| (code, words));
        let told = story("portal:results", when, &told);
        save.archive.0.stories.insert(id.clone(), told);
        let card = article(&mut save, 1, wanted).unwrap().unwrap().card;
        (card.headline, card.summary)
    };
    let (headline_in, summary) = headline(["en", "pt-BR"], "pt-BR");
    assert_eq!(headline_in, "A team:strong venceu o Us");
    assert_eq!(summary, "Na Cup, cansada");
    // A story told in another language follows that language.
    assert_eq!(
        headline(["pt-BR", "ko"], "de").0,
        "A team:strong venceu o Us"
    );
    assert_eq!(
        headline(["ko", "pt-BR"], "de").0,
        "O team:strong venceu o Us"
    );
}

#[test]
fn a_name_can_end_its_sentence() {
    let mut save = save(1);
    let strong = save.rivals.get_mut(&"team:strong".parse().unwrap());
    strong.unwrap().name = Name::new("Boom!").unwrap();
    let words = ["{$winner}. {$winner}, {$winner}", "{$league}.", "x"];
    let when = save.archive.0.stories[&"story:streak".parse().unwrap()].when;
    let told = story("portal:results", when, &[("en", words)]);
    let id = "story:streak".parse().unwrap();
    save.archive.0.stories.insert(id, told);
    let card = article(&mut save, 1, "en").unwrap().unwrap().card;
    assert_eq!(card.headline, "Boom! Boom!, Boom!");
    assert_eq!(card.summary, "Cup.");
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
fn a_story_without_the_language_is_in_english() {
    for language in ["pt-BR", "en", "nonsense"] {
        assert_eq!(page(2, language).card.headline, "Bush is safe");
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
