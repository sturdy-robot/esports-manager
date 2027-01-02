// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A small world's news.

use std::collections::BTreeMap;

use app::{News, NewsFact, Svg};
use domain::{
    Description, Excerpt, ExcerptId, Keyed, Locale, Name, NewsKind, Place, Portal, Quote, QuoteId,
    QuoteRule, RegionSide, Rule, Scene, SceneId, ShortQuote, Size, Story, StoryText, Storyline,
    StorylineId, Subject, Template, Voice,
};

fn template(words: &str) -> Template {
    Template::new(words, &NewsFact::every_gap()).unwrap()
}

/// The same words in two languages, with the language at the end.
fn both(words: &str) -> Keyed<Template, Locale> {
    let texts = ["pt-BR", "en"].map(|code| {
        let words = template(&format!("{words} {code}"));
        (Locale::new(code).unwrap(), words)
    });
    Keyed::new(texts.into()).unwrap()
}

fn joke() -> Story {
    let texts = ["pt-BR", "en"].map(|code| {
        let text = StoryText {
            headline: template("Ha"),
            summary: template("Haha"),
            body: vec![template("Ha {ha/hi}"), template(code)],
        };
        (Locale::new(code).unwrap(), text)
    });
    Story {
        portal: "portal:all".parse().unwrap(),
        texts: Keyed::new(texts.into()).unwrap(),
    }
}

fn fact(name: &str) -> NewsFact {
    let plain = NewsFact::named(name, None);
    plain.or_else(|_| NewsFact::named(name, Some(3))).unwrap()
}

fn drawing(name: &str) -> Svg {
    Svg(format!("<svg>{name}</svg>"))
}

/// A scene for each kind and each fact.
fn scenes() -> BTreeMap<SceneId, (Scene<NewsFact>, Svg)> {
    let scene = |name: &str, kind: NewsKind, when: Vec<NewsFact>| {
        let name = name.to_lowercase();
        let id = format!("scene:{name}").parse().unwrap();
        (id, (Scene { kind, when }, drawing(&name)))
    };
    let kinds = NewsKind::ALL.map(|kind| scene(&format!("{kind:?}"), kind, Vec::new()));
    let facts = NewsFact::names().map(|name| scene(name, NewsKind::Results, vec![fact(name)]));
    kinds.into_iter().chain(facts).collect()
}

fn storylines() -> BTreeMap<StorylineId, Storyline<NewsFact>> {
    let storyline = |id: &str, size, facts: &[&str], before: &[&str]| {
        let facts = facts.iter().map(|name| fact(name)).collect();
        let before = before.iter().map(|id| id.parse().unwrap()).collect();
        let storyline = Storyline::new(size, facts, before).unwrap();
        (id.parse().unwrap(), storyline)
    };
    let (run, win) = ("storyline:run", "storyline:win");
    BTreeMap::from([
        storyline(run, Size::Big, &["WinnerWon", "Sweep"], &[win]),
        storyline("storyline:upset", Size::Huge, &["Upset"], &[run, win]),
        storyline(win, Size::Small, &["WinnerFirst"], &[]),
    ])
}

/// Every kind of excerpt.
fn excerpts() -> BTreeMap<ExcerptId, Excerpt<NewsFact>> {
    let excerpt = |id: &str, place, subject, words: &str| {
        let is_detail = place == Place::Detail;
        let unless = is_detail.then(|| fact("Sweep"));
        let rule = Rule {
            portal: "portal:all".parse().unwrap(),
            place,
            subject,
            unless: unless.into_iter().collect(),
            side: match place {
                Place::Summary => Some(RegionSide::Won),
                Place::Detail => Some(RegionSide::Lost),
                Place::Title
                | Place::Result
                | Place::WinnerSays
                | Place::LoserSays
                | Place::Next
                | Place::TauntTitle
                | Place::TauntSummary
                | Place::Opening
                | Place::TalkerSays
                | Place::TargetSays
                | Place::Record => None,
            },
            is_harsh: is_detail,
        };
        let texts = both(words);
        (id.parse().unwrap(), Excerpt { rule, texts })
    };
    let run = Subject::Storyline("storyline:run".parse().unwrap());
    let great = Subject::Facts(vec![fact("GreatDay"), fact("Comeback")]);
    let result = "{$winner} {$score} {$loser}";
    let star = "{$player: O|A} {$role} {$player}";
    BTreeMap::from([
        excerpt("excerpt:title", Place::Title, Subject::Any, "{$winner} win"),
        excerpt("excerpt:summary", Place::Summary, run, "That is {$streak}"),
        excerpt("excerpt:result", Place::Result, Subject::Any, result),
        excerpt("excerpt:detail", Place::Detail, great, star),
        excerpt(
            "excerpt:next",
            Place::Next,
            Subject::Any,
            "{$winner_next} next",
        ),
        excerpt(
            "excerpt:won",
            Place::WinnerSays,
            Subject::Any,
            "{$speaker}:",
        ),
        excerpt(
            "excerpt:lost",
            Place::LoserSays,
            Subject::Any,
            "{$speaker}:",
        ),
    ])
}

/// What an article needs before a match.
fn before_match() -> BTreeMap<ExcerptId, Excerpt<NewsFact>> {
    let places = [
        ("taunt_title", Place::TauntTitle, "{$speaker}: {$said}"),
        ("taunt_summary", Place::TauntSummary, "On {$weekday}"),
        ("opening", Place::Opening, "{$speaker_team}"),
        ("talks", Place::TalkerSays, "{$speaker}:"),
        ("answers", Place::TargetSays, "{$speaker} on {$target}:"),
        ("record", Place::Record, "{$last_score}"),
    ];
    let excerpt = |(name, place, words): (&str, Place, &str)| {
        let rule = Rule {
            portal: "portal:all".parse().unwrap(),
            place,
            subject: Subject::Facts(vec![fact("AboutPlayer")]),
            unless: Vec::new(),
            side: None,
            is_harsh: false,
        };
        let texts = both(words);
        let id = format!("excerpt:{name}").parse().unwrap();
        (id, Excerpt { rule, texts })
    };
    places.map(excerpt).into()
}

/// A quote for each nature, and one of each voice.
fn quotes() -> BTreeMap<QuoteId, Quote<NewsFact>> {
    let quote = |name: &str, voice, nature, when: &[&str]| {
        let rule = QuoteRule {
            voice,
            nature,
            when: when.iter().map(|name| fact(name)).collect(),
            unless: vec![fact("Sweep")],
        };
        let texts = both("{$speaker} {was/is} happy");
        let id = format!("quote:{}", name.to_lowercase()).parse().unwrap();
        let short = (voice == Voice::Talker).then(|| {
            let short = ["pt-BR", "en"].map(|code| {
                let short = ShortQuote::new(&format!("happy {code}")).unwrap();
                (Locale::new(code).unwrap(), short)
            });
            Keyed::new(short.into()).unwrap()
        });
        (id, Quote { rule, texts, short })
    };
    let natures = Description::ALL.map(|nature| {
        let name = format!("{nature:?}");
        quote(&name, Voice::Winner, Some(nature), &[])
    });
    let voices = [
        quote("any", Voice::Loser, None, &[]),
        quote("mate", Voice::Teammate, None, &["GreatDay"]),
        quote("own", Voice::Player, None, &["GreatDay", "Upset"]),
        quote("provokes", Voice::Talker, None, &[]),
        quote("replies", Voice::Target, None, &[]),
    ];
    natures.into_iter().chain(voices).collect()
}

pub(crate) fn news() -> News {
    let portal = |name: &str, region: Option<&str>| Portal {
        name: Name::new(name).unwrap(),
        writes: NewsKind::ALL.into(),
        region: region.map(|region| region.parse().unwrap()),
    };
    let plain = portal("Plain", Some("region:brazil"));
    News {
        portals: BTreeMap::from([
            ("portal:all".parse().unwrap(), portal("All", None)),
            ("portal:plain".parse().unwrap(), plain),
        ]),
        portal_logos: BTreeMap::from([("portal:all".parse().unwrap(), drawing("all"))]),
        scenes: scenes(),
        storylines: storylines(),
        excerpts: excerpts().into_iter().chain(before_match()).collect(),
        quotes: quotes(),
        stories: BTreeMap::from([("story:joke".parse().unwrap(), joke())]),
    }
}
