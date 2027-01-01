// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A small world's news.

use std::collections::BTreeMap;

use app::{News, Svg};
use domain::{
    Keyed, Locale, MatchEvent, Name, NewsKind, Occasion, Portal, Scene, Story, StoryText, Template,
};

/// `end` is the last paragraph, and different in each language.
fn text(words: &str, end: &str, when: Occasion) -> StoryText {
    let template = || Template::new(words, when.fills()).unwrap();
    StoryText {
        headline: template(),
        summary: template(),
        body: vec![template(), Template::new(end, &[]).unwrap()],
    }
}

/// One story and one scene for each event, a scene for each kind, and a joke.
pub(crate) fn news() -> News {
    let story = |id: String, when: Occasion, words: &str| {
        let texts =
            ["pt-BR", "en"].map(|code| (Locale::new(code).unwrap(), text(words, code, when)));
        let story = Story {
            portal: "portal:all".parse().unwrap(),
            when,
            texts: Keyed::new(texts.into()).unwrap(),
        };
        (id.parse().unwrap(), story)
    };
    let about = MatchEvent::ALL.map(|event| {
        let when = Occasion::Match {
            event,
            is_harsh: event == MatchEvent::Sweep,
        };
        story(
            format!("story:{event:?}").to_lowercase(),
            when,
            "{$winner} win",
        )
    });
    let joke = story("story:joke".to_owned(), Occasion::Anytime, "Ha");
    let drawing = |name: &str| Svg(format!("<svg>{name}</svg>"));
    let scene = |name: String, scene: Scene| {
        let name = name.to_lowercase();
        (
            format!("scene:{name}").parse().unwrap(),
            (scene, drawing(&name)),
        )
    };
    let kinds = NewsKind::ALL.map(|kind| scene(format!("{kind:?}"), Scene::Of(kind)));
    let events = MatchEvent::ALL.map(|event| scene(format!("{event:?}"), Scene::When(event)));
    let portal = |name: &str| Portal {
        name: Name::new(name).unwrap(),
        writes: NewsKind::ALL.into(),
    };
    News {
        portals: BTreeMap::from([
            ("portal:all".parse().unwrap(), portal("All")),
            ("portal:plain".parse().unwrap(), portal("Plain")),
        ]),
        portal_logos: BTreeMap::from([("portal:all".parse().unwrap(), drawing("all"))]),
        scenes: kinds.into_iter().chain(events).collect(),
        stories: about.into_iter().chain([joke]).collect(),
    }
}
