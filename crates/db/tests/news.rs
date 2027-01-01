// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the news is made of, and the articles of a career.

#[cfg(test)]
mod small;
#[cfg(test)]
mod tamper;

use std::path::Path;
use std::{fs, io};

use app::{
    AboutMatch, Article, BrokenSave, Careers, KeptArticle, NewsArchive, NewsChoices, NotMoved,
    Save, Step, Timeline,
};
use db::{Saves, Stamp};
use domain::Colour;
use small::{coach, drawn, now, world};
use tamper::tamper;

const FIRST: &str = "0000000000000001-100.sqlite";

#[expect(clippy::unnecessary_wraps, reason = "asking the system can fail")]
const fn stamp() -> io::Result<Stamp> {
    Ok(Stamp {
        career: 1,
        seed: 7,
        made: 100,
    })
}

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

#[cfg(test)]
fn about(streak: Option<u32>) -> Article {
    Article {
        day: now().today,
        story: "story:win".parse().unwrap(),
        scene: Some("scene:results".parse().unwrap()),
        about: Some(AboutMatch {
            tournament: "tournament:league".parse().unwrap(),
            winner: "team:them".parse().unwrap(),
            loser: "team:us".parse().unwrap(),
            games: (2, 1),
            is_winner_second: true,
            streak,
        }),
    }
}

#[cfg(test)]
fn joke() -> Article {
    Article {
        day: now().today,
        story: "story:joke".parse().unwrap(),
        scene: None,
        about: None,
    }
}

#[test]
fn a_save_has_its_own_copy_of_the_news() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let news = world().news;
    let ask = |saves: &Saves| saves.ask(Save::news_choices).unwrap().unwrap();
    let choices = NewsChoices {
        stories: news
            .stories
            .iter()
            .map(|(id, story)| (id.clone(), (story.when, None)))
            .collect(),
        scenes: news
            .scenes
            .iter()
            .map(|(id, (scene, _))| (id.clone(), (*scene, None)))
            .collect(),
        last_article: 0,
    };
    assert_eq!(ask(&saves), choices);
    for (id, story) in &news.stories {
        let kept = saves.ask(|save| save.story(id)).unwrap().unwrap();
        assert_eq!(kept, *story, "{id}");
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

// spec: NEWS-010
#[test]
fn a_save_keeps_its_articles() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let written = [about(None), joke(), about(Some(3))];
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
    assert_eq!((of("portal:all"), of("portal:plain")), (3, 0));

    let one = |number| saves.ask(|save| save.article(number)).unwrap().unwrap();
    assert_eq!(one(2).as_ref(), Some(&expected[1]));
    assert_eq!((one(4), one(u32::MAX)), (None, None));

    let choices = saves.ask(Save::news_choices).unwrap().unwrap();
    assert_eq!(choices.last_article, 3);
    let story = |id: &str| choices.stories[&id.parse().unwrap()].1;
    assert_eq!(
        (story("story:win"), story("story:joke")),
        (Some(3), Some(2))
    );
    assert_eq!(story("story:upset"), None);
    let scene = |id: &str| choices.scenes[&id.parse().unwrap()].1;
    assert_eq!(
        (scene("scene:results"), scene("scene:upset")),
        (Some(3), None)
    );
}

#[test]
fn an_article_about_nothing_is_not_kept() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let unknown = [
        Article {
            story: "story:nothing".parse().unwrap(),
            ..joke()
        },
        Article {
            scene: Some("scene:nothing".parse().unwrap()),
            ..joke()
        },
    ];
    for article in unknown {
        assert_eq!(write(&saves, vec![article]), Err(NotMoved::Refused));
    }
}

#[test]
fn damaged_news_is_named() {
    type Ask = fn(&mut db::SaveFile) -> Result<(), BrokenSave>;
    let articles: Ask = |save| save.articles(None, 9).map(drop);
    let choices: Ask = |save| save.news_choices().map(drop);
    let story: Ask = |save| save.story(&"story:win".parse().unwrap()).map(drop);
    let cases = [
        ("UPDATE articles SET day = 'soon'", "soon", articles),
        ("UPDATE articles SET number = -4", "-4", articles),
        ("UPDATE articles SET won = 999", "999", articles),
        ("UPDATE articles SET streak = -5", "-5", articles),
        (
            "UPDATE stories SET event = 'rain' WHERE event = 'win'",
            "rain",
            choices,
        ),
        (
            "UPDATE scenes SET event = 'snow' WHERE event = 'win'",
            "snow",
            choices,
        ),
        (
            "UPDATE scenes SET kind = 'mud' WHERE kind = 'satire'",
            "mud",
            choices,
        ),
        (
            "UPDATE story_texts SET headline = '{$who}'",
            "{$who}",
            story,
        ),
        (
            "UPDATE story_texts SET language = 'X' WHERE place = 1",
            "X",
            story,
        ),
    ];
    for (change, value, ask) in cases {
        let home = tempfile::tempdir().unwrap();
        let saves = career(home.path());
        write(&saves, vec![about(Some(3))]).unwrap();
        for file in fs::read_dir(home.path()).unwrap() {
            let file = file.unwrap().path();
            if file.extension().is_some_and(|end| end == "sqlite") {
                tamper(&file, change);
            }
        }
        let broken = saves.ask(ask).unwrap_err();
        assert!(broken.detail.contains(value), "{change}: {broken:?}");
    }
}
