// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reads the parts of the news from real files, right and wrong ones.

#[cfg(test)]
#[expect(dead_code, reason = "each test file uses a part of it")]
mod disk;

use app::{BadNews, BadPicture, NewsFact, Place, Problem, Reason, Rule, Svg};
use domain::{
    Colour, Description, Gap, NewsKind, Place as Part, RegionSide, Size, Subject, Voice, WordGender,
};

use disk::{Disk, TEAM, changed, fact, locale, needs_base, one, pixels};

const FILE: &str = "base/news.ron";

/// Its lines start at 1, so a test can count them.
const NEWS: &str = r#"(
  portals: {"portal:menos": (name: "Menos", logo: "logo.svg", writes: [Results, Satire])},
  scenes: {
    "scene:arena": (picture: "arena.svg", kind: Results),
    "scene:upset": (picture: "arena.svg", kind: Results, when: [Upset]),
  },
  storylines: {
    "storyline:again": (size: Big, facts: [WinnerWon(3), Sweep]),
    "storyline:upset_again": (size: Huge, facts: [Upset], before: ["storyline:again"]),
  },
  excerpts: {
    "excerpt:title": (portal: "portal:menos", part: Title, text: {"en": "{$winner} win"}),
    "excerpt:summary": (portal: "portal:menos", part: Summary, text: {"en": "It was {$score}."}),
    "excerpt:result": (
      portal: "portal:menos",
      part: Result,
      text: {
        "pt-BR": "{O|A $winner} ganhou {do|da $loser} por {$score}.",
        "en": "{$winner} {beat/saw off} {$loser} {$score}.",
      },
    ),
    "excerpt:again": (
      portal: "portal:menos",
      part: Detail,
      storyline: "storyline:again",
      text: {"en": "That is {$streak} in a row."},
    ),
    "excerpt:star": (
      portal: "portal:menos",
      part: Detail,
      when: [GreatDay],
      unless: [WonAlone],
      side: Won,
      harsh: true,
      text: {"en": "{$player} finished {$kda}."},
    ),
    "excerpt:next": (portal: "portal:menos", part: Next, text: {"en": "{$winner_next} next."}),
    "excerpt:won": (portal: "portal:menos", part: WinnerSays, text: {"en": "{$speaker}:"}),
    "excerpt:lost": (
      portal: "portal:menos",
      part: LoserSays,
      text: {"en": "{$speaker_role} {$speaker} on {$player}:"},
    ),
  },
  quotes: {
    "quote:star": (
      by: Teammate,
      nature: Modest,
      when: [Best],
      unless: [WonAlone],
      text: {"en": "{$player} carried us."},
    ),
  },
  stories: {"story:duck": (
    portal: "portal:menos",
    text: {
      "pt-BR": (headline: "Pato assina", summary: "Por pão.", body: ["Ele veio.", "Fim."]),
      "en": (headline: "Duck signs", summary: "For bread.", body: ["It {came/swam}."]),
    },
  )},
)"#;

const DRAWING: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 400"><path fill="var(--a)" d="M0 0h9"/></svg>"#;

fn with(news: &str) -> Disk {
    Disk::with_base()
        .write("base/logo.svg", DRAWING)
        .write("base/arena.svg", DRAWING)
        .write(FILE, news)
}

/// What is wrong after changing one part of a good file.
fn wrong(good: &str, bad: &str) -> Problem {
    with(&changed(NEWS, good, bad)).problem()
}

const fn at(line: usize, column: usize) -> Place {
    Place { line, column }
}

#[test]
fn a_package_says_what_the_news_is_made_of() {
    let news = with(NEWS).load(&["base"]).unwrap().news;
    let menos = "portal:menos".parse().unwrap();
    let portal = &news.portals[&menos];
    assert_eq!(portal.name.to_string(), "Menos");
    let writes = [NewsKind::Results, NewsKind::Satire];
    assert_eq!(portal.writes, writes.into());
    assert_eq!(portal.region, None);
    assert_eq!(news.portal_logos[&menos], Svg(DRAWING.to_owned()));

    let scenes: Vec<_> = news.scenes.values().map(|(scene, _)| scene).collect();
    assert!(scenes.iter().all(|scene| scene.kind == NewsKind::Results));
    let when: Vec<_> = scenes.iter().map(|scene| scene.when.clone()).collect();
    assert_eq!(when, [vec![], vec![fact("Upset", None)]]);

    let story = &news.stories[&"story:duck".parse().unwrap()];
    let languages: Vec<String> = story
        .texts
        .iter()
        .map(|(code, _)| code.to_string())
        .collect();
    assert_eq!(languages, ["pt-BR", "en"]);
    let text = story.texts.get(&locale("pt-BR")).unwrap();
    assert_eq!(text.headline.to_string(), "Pato assina");
    assert_eq!(text.summary.to_string(), "Por pão.");
    let body: Vec<String> = text.body.iter().map(ToString::to_string).collect();
    assert_eq!(body, ["Ele veio.", "Fim."]);
}

#[test]
fn a_package_has_excerpts() {
    let news = with(NEWS).load(&["base"]).unwrap().news;
    let excerpt = |id: &str| &news.excerpts[&format!("excerpt:{id}").parse().unwrap()];
    let places = ["title", "summary", "result", "again", "won", "lost", "next"]
        .map(|id| excerpt(id).rule.place);
    assert_eq!(places, Part::ALL[..7]);

    let result = excerpt("result");
    assert_eq!(result.rule.portal, "portal:menos".parse().unwrap());
    assert!(result.rule.is_for_any());
    let text = result.texts.get(&locale("pt-BR")).unwrap();
    let gaps = [Gap::WINNER, Gap::WINNER, Gap::LOSER, Gap::LOSER, Gap::SCORE];
    assert_eq!(text.gaps().collect::<Vec<_>>(), gaps);

    let again = Subject::Storyline("storyline:again".parse().unwrap());
    assert_eq!(excerpt("again").rule.subject, again);

    let star = &excerpt("star").rule;
    assert_eq!(star.subject, Subject::Facts(vec![fact("GreatDay", None)]));
    assert_eq!(star.unless, [fact("WonAlone", None)]);
    assert_eq!((star.side, star.is_harsh), (Some(RegionSide::Won), true));
    let lost = NEWS.replace("side: Won", "side: Lost");
    let news = with(&lost).load(&["base"]).unwrap().news;
    let star = &news.excerpts[&"excerpt:star".parse().unwrap()].rule;
    assert_eq!(star.side, Some(RegionSide::Lost));
}

// spec: PKGE-039
#[test]
fn a_package_says_what_people_can_say() {
    let quote = |text: &str| {
        let quotes = with(text).load(&["base"]).unwrap().news.quotes;
        quotes.into_values().next().unwrap()
    };
    let star = quote(NEWS);
    assert_eq!(star.rule.voice, Voice::Teammate);
    assert_eq!(star.rule.nature, Some(Description::Modest));
    assert_eq!(star.rule.when, [fact("Best", None)]);
    assert_eq!(star.rule.unless, [fact("WonAlone", None)]);
    let text = star.texts.get(&locale("en")).unwrap();
    assert_eq!(text.to_string(), "{$player} carried us.");

    for nature in Description::ALL {
        let written = NEWS.replace("nature: Modest", &format!("nature: {nature:?}"));
        assert_eq!(quote(&written).rule.nature, Some(nature));
    }
    let any = |by: &str| {
        let plain = NEWS.replace("by: Teammate", &format!("by: {by}"));
        let plain = plain.replace("      nature: Modest,\n      when: [Best],\n", "");
        quote(&plain.replace("{$player} carried us.", "{$speaker} is happy.")).rule
    };
    assert_eq!(
        (any("Winner").voice, any("Winner").nature),
        (Voice::Winner, None)
    );
    assert_eq!(
        (any("Loser").voice, any("Loser").when),
        (Voice::Loser, vec![])
    );
    let own = quote(&NEWS.replace("by: Teammate", "by: Player"));
    assert_eq!(own.rule.voice, Voice::Player);
}

// spec: PKGE-039
#[test]
fn a_quote_has_a_speaker() {
    let speaker = wrong("by: Teammate", "by: Winner");
    assert_eq!(speaker.field.as_deref(), Some("by"));
    assert_eq!(speaker.reason, Reason::News(BadNews::UnknownSpeaker));

    let facts = wrong(
        "by: Teammate,\n      nature: Modest,\n      when: [Best]",
        "by: Winner,\n      when: [Sweep, LastGame]",
    );
    assert_eq!(facts.field.as_deref(), Some("when"));
    assert!(matches!(
        facts.reason,
        Reason::News(BadNews::NeverTogether(..))
    ));
    let known = |facts: &[NewsFact], more: &[Gap]| {
        let gaps = NewsFact::gaps_of(facts)
            .into_iter()
            .chain(more.iter().copied());
        gaps.map(|gap| gap.to_string()).collect::<Vec<_>>()
    };
    let gap = wrong("{$player} carried us.", "As a {$speaker_role}, no.");
    let star = [fact("Best", None)];
    let (found, known_to_star) = ("{$speaker_role}".to_owned(), known(&star, &[Gap::SPEAKER]));
    assert_eq!(
        gap.reason,
        Reason::UnknownOption {
            found,
            known: known_to_star
        }
    );

    let long = "a".repeat(301);
    let problem = wrong("{$player} carried us.", &long);
    let rule = Rule::Paragraph { most: 300 };
    assert_eq!(
        problem.reason,
        Reason::NotAllowed {
            rule,
            found: long.clone()
        }
    );
    assert!(
        with(&NEWS.replace("{$player} carried us.", &long[1..]))
            .load(&["base"])
            .is_ok()
    );

    // Nobody knows who talks without these words.
    let nobody = wrong("{\"en\": \"{$speaker}:\"}", "{\"en\": \"Someone:\"}");
    let (names, language) = (vec!["{$speaker}".to_owned()], "en".to_owned());
    let reason = BadNews::MissingNames { names, language };
    assert_eq!(nobody.reason, Reason::News(reason));
}

// spec: PRES-020
#[test]
fn an_article_can_bring_back_what_was_said() {
    let about = |facts: &str, words: &str| {
        let text = changed(NEWS, "when: [GreatDay]", &format!("when: [{facts}]"));
        with(&changed(&text, "{$player} finished {$kda}.", words))
    };
    let words = "{$player} told {$target}, a {$target_role}, {$said}.";
    for fact in ["WinnerTalked", "LoserTalked", "AnsweredBack"] {
        assert!(about(fact, words).load(&["base"]).is_ok(), "{fact}");
    }
    let unknown = |problem: Problem, gap: &str| {
        let Reason::UnknownOption { found, known } = problem.reason else {
            panic!("{:?}", problem.reason);
        };
        assert_eq!(found, gap);
        assert!(!known.contains(&found));
    };
    unknown(about("GreatDay", words).problem(), "{$target}");
    // Nobody quotes someone inside of a quote.
    let quote = changed(NEWS, "when: [Best]", "when: [LoserTalked]");
    let quote = |words| with(&changed(&quote, "{$player} carried us.", words));
    assert!(
        quote("{$target} said {$player} talks.")
            .load(&["base"])
            .is_ok()
    );
    unknown(quote("{$player}: {$said}").problem(), "{$said}");
}

// spec: STRY-006
#[test]
fn a_mod_can_add_a_storyline() {
    let storyline = r#"(size: Small, facts: [Comeback(3000)], before: ["storyline:again"])"#;
    let world = with(NEWS)
        .write("mod/manifest.ron", needs_base("1.0.0"))
        .write("mod/gold.ron", one("storyline:gold", storyline))
        .load(&["base", "mod"])
        .unwrap();
    let storylines = &world.news.storylines;
    let of = |id: &str| &storylines[&format!("storyline:{id}").parse().unwrap()];
    assert_eq!(of("gold").size(), Size::Small);
    assert_eq!(of("gold").facts(), [fact("Comeback", Some(3000))]);
    let before = ["storyline:again".parse().unwrap()];
    assert_eq!(*of("gold").before(), before.into());
    assert_eq!(of("again").size(), Size::Big);
    let again = [fact("WinnerWon", Some(3)), fact("Sweep", None)];
    assert_eq!(of("again").facts(), again);
    assert_eq!(of("upset_again").size(), Size::Huge);
}

#[test]
fn every_word_of_the_format_is_read() {
    let kinds = NewsKind::ALL.map(|kind| format!("{kind:?}"));
    let all = NEWS.replace("[Results, Satire]", &format!("[{}]", kinds.join(", ")));
    let news = with(&all).load(&["base"]).unwrap().news;
    let portal = news.portals.into_values().next().unwrap();
    assert_eq!(portal.writes, NewsKind::ALL.into());

    for name in NewsFact::names() {
        let plain = NewsFact::named(name, None).map(|fact| (name.to_owned(), fact));
        let (written, fact) = plain.unwrap_or_else(|_| (format!("{name}(7)"), fact(name, Some(7))));
        if fact.is_before_match() {
            continue;
        }
        let text = NEWS.replace("when: [Upset]", &format!("when: [{written}]"));
        let news = with(&text).load(&["base"]).unwrap().news;
        let (scene, _) = &news.scenes[&"scene:upset".parse().unwrap()];
        assert_eq!(scene.when, [fact], "{written}");
    }
}

// spec: PKGE-038
#[test]
fn a_fact_that_does_not_exist_is_named() {
    let problem = wrong("when: [Upset]", "when: [Upsett]");
    assert_eq!(problem.place.map(|place| place.line), Some(5));
    assert_eq!(problem.field.as_deref(), Some("when[0]"));
    let Reason::UnknownOption { found, known } = problem.reason else {
        panic!("{:?}", problem.reason);
    };
    assert_eq!(found, "Upsett");
    assert_eq!(known, NewsFact::names().collect::<Vec<_>>());

    let number = |written: &str| wrong("WinnerWon(3)", written).reason;
    let refused = |rule, found: &str| Reason::NotAllowed {
        rule,
        found: found.to_owned(),
    };
    let count = Rule::Count { least: 1, most: 64 };
    assert_eq!(number("WinnerWon(0)"), refused(count, "0"));
    assert_eq!(number("WinnerWon(65)"), refused(count, "65"));
    assert_eq!(number("Comeback(0)"), refused(Rule::Amount, "0"));
    assert_eq!(number("Comeback(-5)"), refused(Rule::Amount, "-5"));
    // A number is missing, and one is too many.
    assert!(matches!(
        number("WinnerWon"),
        Reason::WrongType(_) | Reason::Grammar(_)
    ));
    assert!(matches!(
        number("Upset(3)"),
        Reason::WrongType(_) | Reason::Grammar(_)
    ));
}

// spec: STRY-007
#[test]
fn facts_have_to_go_together() {
    let never = |one: &str, other: &str| {
        Reason::News(BadNews::NeverTogether(one.to_owned(), other.to_owned()))
    };
    let facts = "facts: [WinnerWon(3), Sweep]";
    let wrong_facts = |written: &str| wrong(facts, &format!("facts: [{written}]")).reason;
    assert_eq!(wrong_facts("Sweep, LastGame"), never("Sweep", "LastGame"));
    assert_eq!(wrong_facts("LastGame, Sweep"), never("LastGame", "Sweep"));
    let twice = Reason::News(BadNews::SameFact("WinnerWon(3)".to_owned()));
    assert_eq!(wrong_facts("WinnerWon(3), WinnerWon(5)"), twice);
    assert_eq!(wrong_facts(""), Reason::Empty);

    let scene = wrong("when: [Upset]", "when: [Sweep, LastGame]");
    assert_eq!(scene.reason, never("Sweep", "LastGame"));
    let excerpt = wrong("when: [GreatDay]", "when: []");
    assert_eq!(excerpt.field.as_deref(), Some("when"));
    assert_eq!(excerpt.reason, Reason::Empty);
}

#[test]
fn an_excerpt_is_about_one_thing() {
    let both = wrong(
        "when: [GreatDay],",
        "when: [GreatDay], storyline: \"storyline:again\",",
    );
    assert_eq!(both.field.as_deref(), Some("when"));
    assert_eq!(both.reason, Reason::News(BadNews::TwoSubjects));

    let neither = wrong("      storyline: \"storyline:again\",\n", "");
    assert_eq!(neither.field.as_deref(), Some("part"));
    assert_eq!(neither.reason, Reason::News(BadNews::DetailForAny));
}

#[test]
fn the_news_only_mentions_what_is_there() {
    let missing = |good: &str, bad: &str, id: &str| {
        let problem = wrong(good, bad);
        assert_eq!(problem.reason, Reason::NoSuchThing(id.to_owned()));
        problem.field.unwrap()
    };
    let field = missing(
        "storyline: \"storyline:again\"",
        "storyline: \"storyline:x\"",
        "storyline:x",
    );
    assert_eq!(field, "storyline");
    let field = missing(
        "before: [\"storyline:again\"]",
        "before: [\"storyline:x\"]",
        "storyline:x",
    );
    assert_eq!(field, "before");
    let writes = "writes: [Results, Satire]";
    let region = |id: &str| format!("{writes}, region: \"{id}\"");
    let field = missing(writes, &region("region:mars"), "region:mars");
    assert_eq!(field, "region");
    let story = "(\n    portal: \"portal:menos\"";
    let field = missing(story, &story.replace("menos", "mais"), "portal:mais");
    assert_eq!(field, "portal");

    let news = with(&NEWS.replace(writes, &region("region:brazil")));
    let news = news.load(&["base"]).unwrap().news;
    let portal = news.portals.into_values().next().unwrap();
    assert_eq!(portal.region, Some("region:brazil".parse().unwrap()));
}

// spec: PKGE-035
#[test]
fn a_result_says_who_beat_whom() {
    let problem = wrong(
        "{$winner} {beat/saw off} {$loser} {$score}.",
        "{$winner} won.",
    );
    assert_eq!(problem.field.as_deref(), Some("text.en"));
    let names = vec!["{$loser}".to_owned(), "{$score}".to_owned()];
    let language = "en".to_owned();
    let reason = BadNews::MissingNames { names, language };
    assert_eq!(problem.reason, Reason::News(reason));
}

// spec: PKGE-036
#[test]
fn a_portal_can_write_about_every_match() {
    for (place, excerpt) in [
        ("Title", "title"),
        ("Summary", "summary"),
        ("Result", "result"),
    ] {
        let only_upsets = NEWS.replace(
            &format!("part: {place},"),
            &format!("part: {place}, when: [Upset],"),
        );
        let problem = with(&only_upsets).problem();
        let reason = BadNews::NoPart {
            portal: "portal:menos".to_owned(),
            part: place.to_owned(),
        };
        assert_eq!(problem.reason, Reason::News(reason), "{excerpt}");
        assert_eq!(problem.place.map(|place| place.line), Some(2));
    }

    // Nobody has a next match after a final.
    let only_next = NEWS.replace("part: Title,", "part: Title, when: [Upset],");
    let next = r#"(portal: "portal:menos", part: Title, text: {"en": "{$winner} now face {$winner_next}"})"#;
    let problem = with(&only_next)
        .write("base/next.ron", one("excerpt:after", next))
        .problem();
    let reason = BadNews::NoPart {
        portal: "portal:menos".to_owned(),
        part: "Title".to_owned(),
    };
    assert_eq!(problem.reason, Reason::News(reason));

    // A portal that only jokes needs none of them.
    let start = NEWS.find("  excerpts: {").unwrap();
    let end = NEWS.find("  stories: {").unwrap();
    let joker = format!("{}{}", &NEWS[..start], &NEWS[end..]);
    assert!(with(&joker).load(&["base"]).is_ok());
}

// spec: PKGE-037
#[test]
fn the_excerpts_of_a_portal_share_a_language() {
    let korean = NEWS.replace(r#""en": "{$winner} win""#, r#""ko": "{$winner}""#);
    let problem = with(&korean).problem();
    let reason = BadNews::NoSharedLanguage("portal:menos".to_owned());
    assert_eq!(problem.reason, Reason::News(reason));
    assert_eq!(problem.place.map(|place| place.line), Some(2));
}

// spec: PKGE-028
// spec: PKGE-032
#[test]
fn a_team_has_a_gender_in_each_language() {
    let with = |genders: &str| {
        let team = TEAM.replace("tag:", &format!("gender: {{{genders}}}, tag:"));
        Disk::with_base().write("base/teams/jacare.ron", one("team:jacare", &team))
    };
    let world = with("\"pt-BR\": Feminine, \"de\": Neuter, \"es\": Masculine").load(&["base"]);
    let team = &world.unwrap().teams[&"team:jacare".parse().unwrap()];
    let genders = team
        .genders
        .iter()
        .map(|(code, gender)| (code.to_string(), gender));
    let expected = [
        ("de", WordGender::Neuter),
        ("es", WordGender::Masculine),
        ("pt-BR", WordGender::Feminine),
    ];
    let expected = expected.map(|(code, gender)| (code.to_owned(), gender));
    assert_eq!(genders.collect::<Vec<_>>(), expected);

    for wrong in ["\"brazil\": Feminine", "\"pt-BR\": Girly"] {
        let problem = with(wrong).problem();
        assert!(
            problem
                .field
                .is_some_and(|field| field.starts_with("gender")),
            "{wrong}"
        );
    }
}

// spec: PKGE-033
#[test]
fn an_excerpt_can_follow_the_gender_of_a_name() {
    let good = "{$winner} win";
    for text in ["{O|A $winner} win", "{$winner: Cansado|Cansada}"] {
        let news = NEWS.replace(good, text);
        assert!(with(&news).load(&["base"]).is_ok(), "{text}");
    }
    for text in ["{o|a $score}", "{o $winner}"] {
        let Reason::UnknownOption { found, .. } = wrong(good, text).reason else {
            panic!("{text}");
        };
        assert_eq!(found, text);
    }
}

#[test]
fn a_team_has_a_main_colour() {
    let with_colour = |colour: &str| {
        let team = TEAM.replace("tag:", &format!("colour: \"{colour}\", tag:"));
        Disk::with_base().write("base/teams/jacare.ron", one("team:jacare", &team))
    };
    let world = with_colour("#E5203a").load(&["base"]).unwrap();
    let team = world.teams.into_values().next().unwrap();
    assert_eq!(team.colour, Colour::new("#e5203a"));

    let problem = with_colour("red").problem();
    assert_eq!(problem.field.as_deref(), Some("colour"));
    let (rule, found) = (Rule::Colour, "red".to_owned());
    assert_eq!(problem.reason, Reason::NotAllowed { rule, found });
}

// spec: PKGE-029
#[test]
fn a_mod_can_add_a_scene() {
    let scene = "(picture: \"bus.svg\", kind: Transfers)";
    let world = with(NEWS)
        .write("mod/manifest.ron", needs_base("1.0.0"))
        .write("mod/bus.svg", DRAWING)
        .write("mod/bus.ron", one("scene:bus", scene))
        .load(&["base", "mod"])
        .unwrap();
    assert_eq!(world.news.scenes.len(), 3);
    let (scene, _) = &world.news.scenes[&"scene:bus".parse().unwrap()];
    assert_eq!((scene.kind, scene.when.len()), (NewsKind::Transfers, 0));
}

// spec: PKGE-030
#[test]
fn a_gap_that_the_game_cannot_fill_is_named() {
    let problem = wrong("{$winner} win", "So {$winer} win");
    assert_eq!(problem.file, FILE);
    assert_eq!(problem.place, Some(at(12, 77)));
    assert_eq!(problem.field.as_deref(), Some("text.en"));
    let unknown = |found: &str, facts: &[NewsFact]| Reason::UnknownOption {
        found: found.to_owned(),
        known: NewsFact::gaps_of(facts)
            .iter()
            .map(ToString::to_string)
            .collect(),
    };
    assert_eq!(problem.reason, unknown("{$winer}", &[]));

    // Only an excerpt about a streak knows how long it is.
    let streak = wrong("WinnerWon(3), Sweep", "Sweep");
    assert_eq!(streak.field.as_deref(), Some("text.en"));
    assert_eq!(streak.place.map(|place| place.line), Some(26));
    assert_eq!(streak.reason, unknown("{$streak}", &[fact("Sweep", None)]));
    let player = wrong("when: [GreatDay]", "when: [Upset]");
    assert_eq!(player.reason, unknown("{$player}", &[fact("Upset", None)]));

    // A story is about nothing that happened.
    let story = wrong("For bread.", "For {$winner}.");
    let (found, known) = ("{$winner}".to_owned(), Vec::new());
    assert_eq!(story.reason, Reason::UnknownOption { found, known });
    assert_eq!(story.field.as_deref(), Some("text.en.summary"));

    // The file has the brace in another way, so nobody knows its line.
    let hidden = wrong("It was {$score}.", r"It was it \u{7D}");
    assert_eq!(hidden.place, None);
    assert_eq!(hidden.reason, unknown("}", &[]));
}

// spec: PKGE-031
#[test]
fn a_portal_only_writes_its_kinds_of_news() {
    let other = |kind: &str, writes: &str| {
        Reason::News(BadNews::OtherPortal {
            portal: "portal:menos".to_owned(),
            kind: kind.to_owned(),
            writes: vec![writes.to_owned()],
        })
    };
    let story = wrong("[Results, Satire]", "[Results]");
    assert_eq!(story.place, Some(at(55, 13)));
    assert_eq!(story.field.as_deref(), Some("portal"));
    assert_eq!(story.reason, other("Satire", "Results"));

    let problems = with(&NEWS.replace("[Results, Satire]", "[Satire]")).problems(&["base"]);
    assert_eq!(problems.len(), 8);
    let reason = other("Results", "Satire");
    assert!(problems.iter().all(|problem| problem.reason == reason));
}

#[test]
fn a_story_has_words() {
    let start = NEWS.find("    text: {\n      \"pt-BR\": (").unwrap();
    let silent = format!("{}    text: {{}},\n  )}},\n)", &NEWS[..start]);
    let problem = with(&silent).problem();
    assert_eq!(problem.field.as_deref(), Some("text"));
    assert_eq!(problem.reason, Reason::Empty);

    let twice = wrong("\"en\": (", "\"pt-BR\": (");
    assert_eq!(twice.field.as_deref(), Some("text"));
    assert_eq!(twice.reason, Reason::Repeated("pt-BR".to_owned()));

    let too_many = Reason::News(BadNews::Paragraphs { most: 5 });
    let none = wrong("[\"It {came/swam}.\"]", "[]");
    assert_eq!(none.field.as_deref(), Some("text.en.body"));
    assert_eq!(none.reason, too_many);
    let paragraphs = |count| format!("[{}]", vec!["\"x\""; count].join(", "));
    let long = NEWS.replace("[\"It {came/swam}.\"]", &paragraphs(5));
    assert!(with(&long).load(&["base"]).is_ok());
    assert_eq!(
        wrong("[\"It {came/swam}.\"]", &paragraphs(6)).reason,
        too_many
    );
}

#[test]
fn a_portal_writes_something() {
    assert_eq!(wrong("[Results, Satire]", "[]").reason, Reason::Empty);
}

#[test]
fn a_scene_is_wide_and_only_results_have_facts() {
    let problem = wrong("kind: Results, when", "kind: Awards, when");
    assert_eq!(problem.reason, Reason::News(BadNews::FactsWithoutMatch));

    let not_a_scene = Reason::Picture(BadPicture::NotAScene("bad.svg".to_owned()));
    let scene = "(picture: \"bad.svg\", kind: Results)";
    let one_scene = || Disk::with_base().write("base/bad.ron", one("scene:bad", scene));
    for view in [
        "0 0 400 400",
        "0 0 400 800",
        "0 0 800",
        "a b c d",
        "0 0 800 399",
        "0 0 800.5 400",
    ] {
        let drawing = DRAWING.replace("0 0 800 400", view);
        let problem = one_scene().write("base/bad.svg", drawing).problem();
        assert_eq!(problem.reason, not_a_scene, "{view}");
    }
    let square = pixels(9, 9, image::ImageFormat::Png);
    let problem = one_scene().write("base/bad.svg", DRAWING.replace("viewBox", "view"));
    assert_eq!(problem.problem().reason, not_a_scene);

    let of_pixels = Disk::with_base()
        .write(
            "base/bad.ron",
            one("scene:bad", &scene.replace("bad.svg", "bad.png")),
        )
        .write("base/bad.png", square);
    let not_svg = BadPicture::NotAScene("bad.png".to_owned());
    assert_eq!(of_pixels.problem().reason, Reason::Picture(not_svg));

    // A drawing with a problem of its own is one problem, not two.
    let broken = one_scene().write("base/bad.svg", "Hello").problem();
    assert_eq!(broken.file, "base/bad.svg");
}

#[test]
fn each_rule_of_the_news_is_named() {
    let long = "x".repeat(501);
    let cases = [
        ("Duck signs", &long[..101], Rule::Headline { most: 100 }),
        ("For bread.", &long[..161], Rule::About { most: 160 }),
        ("It {came/swam}.", &long, Rule::Paragraph { most: 500 }),
        ("{$winner} win", &long[..101], Rule::Headline { most: 100 }),
        ("It was {$score}.", &long[..161], Rule::About { most: 160 }),
        (
            "That is {$streak} in a row.",
            &long,
            Rule::Paragraph { most: 500 },
        ),
        ("{$winner} win", " win", Rule::Headline { most: 100 }),
        ("{$winner} win", "", Rule::Headline { most: 100 }),
        ("\"en\": \"{$winner} win", "\"EN\": \"x", Rule::Locale),
        (
            "portals: {\"portal:menos",
            "portals: {\"Menos",
            Rule::PortalId,
        ),
        ("scene:arena", "Arena", Rule::SceneId),
        ("story:duck", "Duck", Rule::StoryId),
        ("storyline:upset_again", "Again", Rule::StorylineId),
        ("excerpt:title", "Title", Rule::ExcerptId),
    ];
    for (good, bad, rule) in cases {
        let found = bad
            .trim_start_matches("portals: {")
            .trim_end_matches("\": \"x")
            .trim_matches('"')
            .to_owned();
        let problems = with(&NEWS.replace(good, bad)).problems(&["base"]);
        let expected = Reason::NotAllowed { rule, found };
        assert!(
            problems.iter().any(|one| one.reason == expected),
            "{problems:?}"
        );
    }
}
