// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the news is made of, and the articles of a career.

#[cfg(test)]
mod small;
#[cfg(test)]
mod stamp;
#[cfg(test)]
mod tamper;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use app::{
    AboutMatch, AboutTaunt, Action, Article, ArticleContent, BrokenSave, Careers, Ending,
    GenreContent, KeptArticle, KeptTalk, KeptTaunt, MatchArticle, MatchId, NewsArchive,
    NewsChoices, NewsFact, NotMoved, Response, Save, Step, Talk, TauntArticle, Timeline,
    UsedExcerpt, UsedQuote, UsedStoryline, Value,
};
use db::Saves;
use domain::{
    Approach, Available, AvailableQuote, Colour, Excerpt, Gap, Key, Moment, Outcome, Reaction,
    Stand, Told, Topic, Weekday,
};
use small::{coach, drawn, now, world};
use stamp::stamp;
use tamper::tamper;

const FIRST: &str = "0000000000000001-100.sqlite";

#[cfg(test)]
fn career(folder: &Path) -> Saves {
    let saves = Saves::resume(folder.to_owned(), stamp);
    if saves.ask(Save::now).unwrap().is_none() {
        saves.begin(&world(), &coach(), &drawn(), &now()).unwrap();
    }
    saves
}

#[cfg(test)]
fn write(saves: &Saves, articles: Vec<Article>) -> Result<(), NotMoved> {
    let mut step = Some(Step {
        articles,
        ..Step::on(now().today)
    });
    saves.advance(&mut |_| Ok(step.take()))
}

/// An article about a match, with the storylines that it tells.
#[cfg(test)]
fn about(storylines: &[(&str, Option<u32>)]) -> Article {
    let values = [
        ("player", Value::Player("player:a".parse().unwrap())),
        ("role", Value::Role("role:mid".parse().unwrap())),
        ("winner_next", Value::Team("team:us".parse().unwrap())),
        ("winner_place", Value::Place(3)),
        ("gold", Value::Number(6200)),
        ("kda", Value::Text("9/2/5".to_owned())),
    ];
    let values = values.map(|(gap, value)| (gap.to_owned(), value));
    let used = |id: &str, pick, values| UsedExcerpt {
        id: id.parse().unwrap(),
        pick,
        values,
        said: None,
    };
    let said = UsedQuote {
        id: "quote:any".parse().unwrap(),
        pick: 9,
    };
    Article {
        day: now().today,
        portal: "portal:all".parse().unwrap(),
        scene: Some("scene:results".parse().unwrap()),
        content: ArticleContent::Match(MatchArticle {
            about: AboutMatch {
                tournament: "tournament:league".parse().unwrap(),
                winner: "team:them".parse().unwrap(),
                loser: "team:us".parse().unwrap(),
                games: (2, 1),
                is_winner_second: true,
            },
            excerpts: vec![
                used("excerpt:title", u32::MAX, BTreeMap::new()),
                used("excerpt:result", 0, BTreeMap::new()),
                used("excerpt:detail", 7, values.into()),
                UsedExcerpt {
                    said: Some(said),
                    ..used("excerpt:lost", 2, BTreeMap::new())
                },
            ],
            storylines: storylines
                .iter()
                .map(|&(id, run)| UsedStoryline {
                    id: id.parse().unwrap(),
                    team: "team:them".parse().unwrap(),
                    run,
                })
                .collect(),
        }),
    }
}

/// A player provokes a rival before a match of the league.
#[cfg(test)]
fn taunt(day: &str, reaction: Reaction) -> Article {
    let [player, rival] = ["player:a", "player:c"].map(|id| id.parse().unwrap());
    let values = |values: Vec<(&str, Value)>| {
        let values = values.into_iter();
        values.map(|(gap, value)| (gap.to_owned(), value)).collect()
    };
    let speaker = ("speaker", Value::Player("player:a".parse().unwrap()));
    let said = ("said", Value::Said("quote:provokes".parse().unwrap()));
    let used = |id: &str, values| UsedExcerpt {
        id: id.parse().unwrap(),
        pick: 1,
        values,
        said: None,
    };
    let sunday = ("weekday", Value::Weekday(Weekday::Sunday));
    Article {
        day: day.parse().unwrap(),
        portal: "portal:all".parse().unwrap(),
        scene: Some("scene:interviews".parse().unwrap()),
        content: ArticleContent::Taunt(TauntArticle {
            about: AboutTaunt {
                of_match: MatchId {
                    tournament: "tournament:league".parse().unwrap(),
                    split: Key::new("winter").unwrap(),
                    stage: Key::new("regular").unwrap(),
                    season: 1,
                    number: 2,
                },
                moment: if reaction == Reaction::Hurt {
                    Moment::AfterWin
                } else {
                    Moment::BeforeMatch
                },
                talker: (player, "team:us".parse().unwrap()),
                rival: (rival, "team:them".parse().unwrap()),
                is_about_team: reaction == Reaction::Motivated,
                is_talker_second: reaction == Reaction::Hurt,
                reaction,
            },
            excerpts: vec![
                used("excerpt:taunt_title", values(vec![speaker.clone(), said])),
                used("excerpt:taunt_summary", values(vec![sunday])),
                UsedExcerpt {
                    said: Some(UsedQuote {
                        id: "quote:provokes".parse().unwrap(),
                        pick: 3,
                    }),
                    ..used("excerpt:talks", values(vec![speaker]))
                },
            ],
        }),
    }
}

#[cfg(test)]
fn joke() -> Article {
    Article {
        day: now().today,
        portal: "portal:all".parse().unwrap(),
        scene: None,
        content: ArticleContent::Satire("story:joke".parse().unwrap()),
    }
}

#[test]
fn a_save_has_its_own_copy_of_the_news() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let news = world().news;
    let ask = |saves: &Saves| saves.ask(Save::news_choices).unwrap().unwrap();
    let of = |excerpt: &Excerpt<NewsFact>| Available {
        rule: excerpt.rule.clone(),
        gaps: excerpt
            .texts
            .iter()
            .flat_map(|(_, text)| text.gaps())
            .collect(),
        last_used: None,
    };
    let excerpts = news.excerpts.iter();
    let quotes = news.quotes.iter().map(|(id, quote)| {
        let quote = AvailableQuote {
            rule: quote.rule.clone(),
            gaps: [Gap::SPEAKER].into(),
            last_used: None,
        };
        (id.clone(), quote)
    });
    let scenes = news.scenes.iter();
    let portals = news.portals.iter();
    let stories = news.stories.iter();
    let choices = NewsChoices {
        portals: portals
            .map(|(id, portal)| (id.clone(), portal.region.clone()))
            .collect(),
        storylines: news.storylines.clone(),
        told: BTreeMap::new(),
        excerpts: excerpts.map(|(id, one)| (id.clone(), of(one))).collect(),
        quotes: quotes.collect(),
        satire: stories
            .map(|(id, story)| (id.clone(), (story.portal.clone(), None)))
            .collect(),
        scenes: scenes
            .map(|(id, (scene, _))| (id.clone(), (scene.clone(), None)))
            .collect(),
        last_article: 0,
    };
    assert_eq!(ask(&saves), choices);
}

#[test]
fn a_save_has_its_own_copy_of_the_words_and_drawings() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let news = world().news;
    for (id, story) in &news.stories {
        let kept = saves.ask(|save| save.story(id)).unwrap().unwrap();
        assert_eq!(kept, *story, "{id}");
    }
    for (id, excerpt) in &news.excerpts {
        let kept = saves.ask(|save| save.excerpt(id)).unwrap().unwrap();
        assert_eq!(kept, excerpt.texts, "{id}");
    }
    for (id, quote) in &news.quotes {
        let kept = saves.ask(|save| save.quote(id)).unwrap().unwrap();
        assert_eq!(kept, quote.texts, "{id}");
    }
    for (id, (_, drawing)) in &news.scenes {
        let kept = saves.ask(|save| save.drawing(id)).unwrap().unwrap();
        assert_eq!(kept, *drawing, "{id}");
    }
    for (id, portal) in &news.portals {
        let kept = saves.ask(|save| save.portal(id)).unwrap().unwrap();
        let logo = news.portal_logos.get(id).cloned();
        assert_eq!(kept, (portal.name.clone(), logo), "{id}");
    }
}

#[test]
fn a_save_keeps_the_colours_of_teams() {
    let home = tempfile::tempdir().unwrap();
    let mut world = world();
    let team = &"team:us".parse().unwrap();
    world.teams.get_mut(team).unwrap().colour = Colour::new("#e5203a");
    let saves = Saves::resume(home.path().to_owned(), stamp);
    saves.begin(&world, &coach(), &drawn(), &now()).unwrap();
    let (kept, _) = saves.ask(|save| save.team(team)).unwrap().unwrap();
    assert_eq!(kept, world.teams[team]);
    tamper(&home.path().join(FIRST), "UPDATE teams SET colour = 'red'");
    let broken = saves.ask(|save| save.team(team)).unwrap_err();
    assert!(broken.detail.contains("red"), "{broken:?}");
}

#[test]
fn a_save_knows_who_a_player_is() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let GenreContent::Moba(content) = world().genre;
    for (id, player) in &content.players {
        let kept = saves.ask(|save| NewsArchive::player(save, id)).unwrap();
        assert_eq!(kept.unwrap(), player.person, "{id}");
    }
    let nobody = "player:nobody".parse().unwrap();
    assert!(
        saves
            .ask(|save| NewsArchive::player(save, &nobody))
            .is_err()
    );
}

// spec: NEWS-010
#[test]
fn a_save_keeps_its_articles() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let written = [
        about(&[("storyline:run", Some(3))]),
        joke(),
        about(&[]),
        about(&[("storyline:run", Some(6))]),
        about(&[("storyline:upset", None), ("storyline:run", Some(9))]),
    ];
    write(&saves, written[..2].to_vec()).unwrap();
    write(&saves, written[2..].to_vec()).unwrap();
    drop(saves);
    let saves = career(home.path());
    let expected: Vec<KeptArticle> = (1..)
        .zip(written)
        .map(|(number, article)| KeptArticle { number, article })
        .collect();
    let newest = |most| {
        saves
            .ask(|save| save.articles(None, most))
            .unwrap()
            .unwrap()
    };
    let all: Vec<KeptArticle> = expected.iter().rev().cloned().collect();
    assert_eq!(newest(9), all);
    assert_eq!(newest(2), all[..2]);
    let of = |portal: &str| {
        let portal = portal.parse().unwrap();
        let articles = saves.ask(|save| save.articles(Some(&portal), 9));
        articles.unwrap().unwrap().len()
    };
    assert_eq!((of("portal:all"), of("portal:plain")), (5, 0));

    let one = |number| saves.ask(|save| save.article(number)).unwrap().unwrap();
    assert_eq!(one(2).as_ref(), Some(&expected[1]));
    assert_eq!((one(6), one(u32::MAX)), (None, None));

    let choices = saves.ask(Save::news_choices).unwrap().unwrap();
    assert_eq!(choices.last_article, 5);
    let excerpt = |id: &str| choices.excerpts[&id.parse().unwrap()].last_used;
    let used = ["excerpt:title", "excerpt:summary"].map(excerpt);
    assert_eq!(used, [Some(5), None]);
    let quote = |id: &str| choices.quotes[&id.parse().unwrap()].last_used;
    assert_eq!((quote("quote:any"), quote("quote:mate")), (Some(5), None));
    assert_eq!(choices.satire[&"story:joke".parse().unwrap()].1, Some(2));
    let scene = |id: &str| choices.scenes[&id.parse().unwrap()].1;
    assert_eq!(
        (scene("scene:results"), scene("scene:upset")),
        (Some(5), None)
    );
    let told = |id: &str| {
        let about = (id.parse().unwrap(), "team:them".parse().unwrap());
        choices.told.get(&about).copied()
    };
    let run = Some(9);
    assert_eq!(told("storyline:run"), Some(Told { article: 5, run }));
    let run = None;
    assert_eq!(told("storyline:upset"), Some(Told { article: 5, run }));
    assert_eq!(told("storyline:win"), None);
}

// spec: PRES-009
#[test]
fn a_save_keeps_who_provoked_whom() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let days = ["2027-01-10", "2027-01-12", "2027-01-14"];
    let written: Vec<Article> = days
        .into_iter()
        .zip(Reaction::ALL)
        .map(|(day, reaction)| taunt(day, reaction))
        .collect();
    write(&saves, written.clone()).unwrap();
    drop(saves);
    let saves = career(home.path());
    let kept = saves.ask(|save| save.articles(None, 9)).unwrap().unwrap();
    let kept: Vec<Article> = kept.into_iter().rev().map(|one| one.article).collect();
    assert_eq!(kept, written);

    let since = |day: &str| {
        let day = day.parse().unwrap();
        saves.ask(|save| save.taunts(day)).unwrap().unwrap()
    };
    let about = written.iter().map(|one| {
        let ArticleContent::Taunt(article) = &one.content else {
            panic!("{one:?}");
        };
        article.about.clone()
    });
    let about = (1..)
        .zip(&written)
        .zip(about)
        .map(|((article, one), about)| KeptTaunt {
            article,
            day: one.day,
            about,
            said: "quote:provokes".parse().unwrap(),
            response: None,
        });
    let about: Vec<_> = about.collect();
    assert_eq!(since("2027-01-10"), about);
    assert_eq!(since("2027-01-11"), about[1..]);
    assert_eq!(since("2027-01-15"), []);

    let choices = saves.ask(Save::news_choices).unwrap().unwrap();
    let quote = &choices.quotes[&"quote:provokes".parse().unwrap()];
    assert_eq!(quote.last_used, Some(3));
    let short = saves.ask(|save| save.short_quote(&"quote:provokes".parse().unwrap()));
    let short = short.unwrap().unwrap();
    let short: Vec<String> = short.iter().map(|(_, words)| words.to_string()).collect();
    assert_eq!(short, ["happy pt-BR", "happy en"]);
}

/// What the coach did about the provocation in the first article. A talk about it
/// is over at once.
#[cfg(test)]
fn response(action: Action) -> Step {
    let today = now().today;
    let held = KeptTalk {
        number: 1,
        talk: Talk {
            player: "player:b".parse().unwrap(),
            topic: Topic::Provoked,
            rival: "team:us".parse().unwrap(),
            asked: today,
        },
        ending: Some(Ending {
            day: today,
            approach: Some(Approach::Listen),
            outcome: Outcome::Good,
        }),
    };
    let day = today;
    Step {
        held: matches!(action, Action::Talk(_)).then_some(held),
        response: Some((1, Response { day, action })),
        ..Step::on(today)
    }
}

// spec: PRES-013
#[test]
fn a_save_keeps_what_the_coach_did_about_it() {
    let stands = Stand::ALL.map(Action::Stand);
    for action in [Action::Talk(1)].into_iter().chain(stands) {
        let home = tempfile::tempdir().unwrap();
        let saves = career(home.path());
        write(&saves, vec![taunt("2027-01-10", Reaction::Hurt)]).unwrap();
        let respond = || {
            let mut step = Some(response(action));
            saves.advance(&mut |_| Ok(step.take()))
        };
        respond().unwrap();
        let kept = || {
            let since = "2027-01-10".parse().unwrap();
            let taunts = saves.ask(|save| save.taunts(since)).unwrap().unwrap();
            (taunts, saves.ask(Save::talks).unwrap().unwrap())
        };
        let (taunts, talks) = kept();
        let day = now().today;
        assert_eq!(taunts[0].response, Some(Response { day, action }));
        let expected: Vec<KeptTalk> = response(action).held.into_iter().collect();
        assert_eq!(talks, expected);
        // Nobody can do two things about it, and then no talk is kept either.
        assert_eq!(respond(), Err(NotMoved::Refused));
        assert_eq!(kept(), (taunts, talks));
    }
}

#[test]
fn a_provocation_needs_a_match() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let mut article = taunt("2027-01-10", Reaction::Hurt);
    let ArticleContent::Taunt(content) = &mut article.content else {
        panic!("{article:?}");
    };
    content.about.of_match.number = 99;
    assert!(write(&saves, vec![article]).is_err());
    assert_eq!(
        saves.ask(|save| save.articles(None, 9)).unwrap().unwrap(),
        []
    );
}

#[test]
fn an_article_about_nothing_is_not_kept() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let unknown = [
        Article {
            content: ArticleContent::Satire("story:nothing".parse().unwrap()),
            ..joke()
        },
        Article {
            scene: Some("scene:nothing".parse().unwrap()),
            ..joke()
        },
        about(&[("storyline:nothing", None)]),
    ];
    for article in unknown {
        assert_eq!(write(&saves, vec![article]), Err(NotMoved::Refused));
    }
}

#[cfg(test)]
type Ask = fn(&mut db::SaveFile) -> Result<(), BrokenSave>;

/// Breaks a save in each of these ways, and checks that the problem has the value.
#[cfg(test)]
fn each_is_named(cases: &[(&str, &str, Ask)]) {
    for (change, value, ask) in cases {
        let home = tempfile::tempdir().unwrap();
        let saves = career(home.path());
        let articles = vec![
            about(&[("storyline:run", Some(3))]),
            taunt("2027-01-10", Reaction::Hurt),
        ];
        write(&saves, articles).unwrap();
        for file in fs::read_dir(home.path()).unwrap() {
            let file = file.unwrap().path();
            if file.extension().is_some_and(|end| end == "sqlite") {
                tamper(&file, change);
            }
        }
        let broken = saves.ask(*ask).unwrap_err();
        assert!(broken.detail.contains(value), "{change}: {broken:?}");
    }
}

#[test]
fn damaged_articles_are_named() {
    let articles: Ask = |save| save.articles(None, 9).map(drop);
    let choices: Ask = |save| save.news_choices().map(drop);
    let taunts: Ask = |save| save.taunts("2026-01-01".parse().unwrap()).map(drop);
    each_is_named(&[
        ("UPDATE taunts SET reaction = 'shrug'", "shrug", articles),
        ("UPDATE taunts SET reaction = 'shrug'", "shrug", taunts),
        ("UPDATE articles SET day = 'soon'", "soon", taunts),
        (
            "UPDATE taunts SET response = 'shrug', responded = '2027-01-11'",
            "shrug",
            taunts,
        ),
        (
            "UPDATE taunts SET response = 'back', responded = 'later'",
            "later",
            taunts,
        ),
        (
            "UPDATE article_values SET value = '8' WHERE kind = 'weekday'",
            "8",
            articles,
        ),
        (
            "UPDATE article_values SET value = 'z' WHERE kind = 'weekday'",
            "z",
            articles,
        ),
        ("UPDATE articles SET day = 'soon'", "soon", articles),
        (
            "UPDATE articles SET won = 999 WHERE won IS NOT NULL",
            "999",
            articles,
        ),
        ("UPDATE article_storylines SET run = -5", "-5", articles),
        ("UPDATE article_storylines SET run = -5", "-5", choices),
        ("UPDATE article_excerpts SET pick = -1", "-1", articles),
        ("UPDATE article_quotes SET pick = -2", "-2", articles),
        (
            "UPDATE article_values SET kind = 'rain' WHERE gap = 'kda'",
            "rain",
            articles,
        ),
        (
            "UPDATE article_values SET value = 'x' WHERE kind = 'number'",
            "x",
            articles,
        ),
        (
            "UPDATE article_values SET value = 'y' WHERE kind = 'place'",
            "y",
            articles,
        ),
    ]);
}

#[test]
fn damaged_rules_of_the_news_are_named() {
    let choices: Ask = |save| save.news_choices().map(drop);
    each_is_named(&[
        ("UPDATE scenes SET facts = 'Snow'", "Snow", choices),
        (
            "UPDATE scenes SET kind = 'mud' WHERE kind = 'satire'",
            "mud",
            choices,
        ),
        ("UPDATE storylines SET size = 'vast'", "vast", choices),
        (
            "UPDATE storylines SET facts = 'Sweep LastGame'",
            "Sweep LastGame",
            choices,
        ),
        ("UPDATE excerpts SET part = 'end'", "end", choices),
        ("UPDATE excerpts SET side = 'left'", "left", choices),
        ("UPDATE excerpts SET unless = 'Fog'", "Fog", choices),
        ("UPDATE quotes SET voice = 'echo'", "echo", choices),
        ("UPDATE quotes SET nature = 'odd'", "odd", choices),
        ("UPDATE quotes SET facts = 'Hail'", "Hail", choices),
    ]);
}

#[test]
fn damaged_words_are_named() {
    let choices: Ask = |save| save.news_choices().map(drop);
    let story: Ask = |save| save.story(&"story:joke".parse().unwrap()).map(drop);
    let excerpt: Ask = |save| save.excerpt(&"excerpt:title".parse().unwrap()).map(drop);
    let quote: Ask = |save| save.quote(&"quote:any".parse().unwrap()).map(drop);
    let short: Ask = |save| {
        let quote = "quote:provokes".parse().unwrap();
        save.short_quote(&quote).map(drop)
    };
    each_is_named(&[
        ("UPDATE quote_texts SET short = ' x'", " x", short),
        (
            "UPDATE quote_texts SET short = NULL",
            "quote:provokes",
            short,
        ),
        ("UPDATE quote_texts SET words = '{$who}'", "{$who}", choices),
        (
            "UPDATE quote_texts SET language = 'X' WHERE place = 1",
            "X",
            quote,
        ),
        (
            "UPDATE excerpt_texts SET words = '{$who}'",
            "{$who}",
            choices,
        ),
        (
            "UPDATE excerpt_texts SET words = '{$who}'",
            "{$who}",
            excerpt,
        ),
        (
            "UPDATE excerpt_texts SET language = 'X' WHERE place = 1",
            "X",
            excerpt,
        ),
        (
            "UPDATE story_texts SET headline = '{$winner}'",
            "{$winner}",
            story,
        ),
        (
            "UPDATE story_texts SET language = 'X' WHERE place = 1",
            "X",
            story,
        ),
    ]);
}
