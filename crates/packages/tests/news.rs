// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reads portals, scenes and stories from real files, right and wrong ones.

#[cfg(test)]
#[expect(dead_code, reason = "each test file uses a part of it")]
mod disk;

use app::{BadNews, BadPicture, Place, Problem, Reason, Rule, Svg};
use domain::{Colour, Locale, MatchEvent, NewsKind, Occasion, Scene, WordGender};

use disk::{Disk, TEAM, needs_base, one, pixels};

const FILE: &str = "base/news.ron";

/// Its lines start at 1, so a test can count them.
const NEWS: &str = r#"(
  portals: {"portal:menos": (name: "Menos", logo: "logo.svg", writes: [Results, Awards])},
  scenes: {
    "scene:arena": (picture: "arena.svg", kind: Results),
    "scene:upset": (picture: "arena.svg", kind: Results, event: Upset),
  },
  stories: {"story:again": (
    portal: "portal:menos",
    when: WinningStreak,
    text: {
      "pt-BR": (
        headline: "{$winner} de novo",
        summary: "Já são {$streak}.",
        body: ["{$loser} perdeu.", "Fim."],
      ),
      "en": (headline: "{$winner} again", summary: "That is {$streak}.", body: ["{$score}."]),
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
    assert_eq!(NEWS.matches(good).count(), 1, "{good}");
    with(&NEWS.replace(good, bad)).problem()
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
    let writes = [NewsKind::Results, NewsKind::Awards];
    assert_eq!(portal.writes, writes.into());
    assert_eq!(news.portal_logos[&menos], Svg(DRAWING.to_owned()));

    let scenes: Vec<Scene> = news.scenes.values().map(|(scene, _)| *scene).collect();
    let expected = [Scene::Of(NewsKind::Results), Scene::When(MatchEvent::Upset)];
    assert_eq!(scenes, expected);

    let story = &news.stories[&"story:again".parse().unwrap()];
    let event = MatchEvent::WinningStreak;
    let is_harsh = false;
    assert_eq!(story.when, Occasion::Match { event, is_harsh });
    let languages: Vec<String> = story
        .texts
        .iter()
        .map(|(code, _)| code.to_string())
        .collect();
    assert_eq!(languages, ["pt-BR", "en"]);
    let text = story.texts.get(&Locale::new("pt-BR").unwrap()).unwrap();
    assert_eq!(text.headline.to_string(), "{$winner} de novo");
    assert_eq!(text.summary.to_string(), "Já são {$streak}.");
    let body: Vec<String> = text.body.iter().map(ToString::to_string).collect();
    assert_eq!(body, ["{$loser} perdeu.", "Fim."]);
}

#[test]
fn every_word_of_the_format_is_read() {
    let kinds = NewsKind::ALL.map(|kind| format!("{kind:?}"));
    let all = NEWS.replace("[Results, Awards]", &format!("[{}]", kinds.join(", ")));
    let news = with(&all).load(&["base"]).unwrap().news;
    let portal = news.portals.into_values().next().unwrap();
    assert_eq!(portal.writes, NewsKind::ALL.into());

    for event in MatchEvent::ALL {
        let text = NEWS
            .replace("WinningStreak", &format!("{event:?}, harsh: true"))
            .replace("event: Upset", &format!("event: {event:?}"))
            .replace("{$streak}", "x");
        let news = with(&text).load(&["base"]).unwrap().news;
        let story = news.stories.into_values().next().unwrap();
        let is_harsh = true;
        assert_eq!(story.when, Occasion::Match { event, is_harsh });
        let scene = &news.scenes[&"scene:upset".parse().unwrap()];
        assert_eq!(scene.0, Scene::When(event));
    }
}

#[test]
fn satire_needs_nothing_to_happen() {
    let satire = NEWS
        .replace("[Results, Awards]", "[Satire]")
        .replace("WinningStreak", "Anytime");
    let gaps = ["{$winner}", "{$loser}", "{$score}", "{$streak}"];
    let satire = gaps.iter().fold(satire, |text, gap| text.replace(gap, "x"));
    let news = with(&satire).load(&["base"]).unwrap().news;
    let story = news.stories.into_values().next().unwrap();
    assert_eq!(story.when, Occasion::Anytime);

    let harsh = satire.replace("Anytime", "Anytime, harsh: true");
    let problem = with(&harsh).problem();
    assert_eq!(problem.field.as_deref(), Some("harsh"));
    assert_eq!(problem.reason, Reason::News(BadNews::HarshSatire));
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
fn a_story_can_follow_the_gender_of_a_name() {
    let good = "{$winner} de novo";
    for text in ["{O|A $winner} de novo", "{$winner: Cansado|Cansada}"] {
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
    assert_eq!(*scene, Scene::Of(NewsKind::Transfers));
}

// spec: PKGE-030
#[test]
fn a_gap_that_the_game_cannot_fill_is_named() {
    let problem = wrong("{$winner} de novo", "é {$winer} de novo");
    assert_eq!(problem.file, FILE);
    assert_eq!(problem.place, Some(at(12, 22)));
    assert_eq!(problem.field.as_deref(), Some("text.pt-BR.headline"));
    let gaps = [
        "{$winner}",
        "{$loser}",
        "{$score}",
        "{$league}",
        "{$streak}",
    ];
    let unknown = |found: &str, known: &[&str]| Reason::UnknownOption {
        found: found.to_owned(),
        known: known.iter().map(|gap| (*gap).to_owned()).collect(),
    };
    assert_eq!(problem.reason, unknown("{$winer}", &gaps));

    // Only a story about a streak knows how long it is.
    let problems = with(&NEWS.replace("WinningStreak", "Win")).problems(&["base"]);
    let fields: Vec<&str> = problems
        .iter()
        .filter_map(|one| one.field.as_deref())
        .collect();
    assert_eq!(fields, ["text.pt-BR.summary"]);
    assert_eq!(problems[0].reason, unknown("{$streak}", &gaps[..4]));

    // The file has the brace in another way, so nobody knows its line.
    let hidden = wrong("Fim.", r"Fim \u{7D}");
    assert_eq!(hidden.reason, unknown("}", &gaps));
}

// spec: PKGE-031
#[test]
fn a_portal_only_tells_its_kinds_of_news() {
    let problem = wrong("[Results, Awards]", "[Transfers, Awards]");
    assert_eq!(problem.place, Some(at(8, 13)));
    assert_eq!(problem.field.as_deref(), Some("portal"));
    let reason = BadNews::OtherPortal {
        portal: "portal:menos".to_owned(),
        kind: "Results".to_owned(),
        writes: vec!["Transfers".to_owned(), "Awards".to_owned()],
    };
    assert_eq!(problem.reason, Reason::News(reason));

    let nobody = wrong(
        "    portal: \"portal:menos\"",
        "    portal: \"portal:mais\"",
    );
    let missing = Reason::NoSuchThing("portal:mais".to_owned());
    assert_eq!((nobody.place, nobody.reason), (Some(at(8, 13)), missing));
}

#[test]
fn a_story_has_words() {
    let start = NEWS.find("    text: {").unwrap();
    let silent = format!("{}    text: {{}},\n  )}},\n)", &NEWS[..start]);
    let problem = with(&silent).problem();
    assert_eq!(problem.field.as_deref(), Some("text"));
    assert_eq!(problem.reason, Reason::Empty);

    let twice = wrong("\"en\": (", "\"pt-BR\": (");
    assert_eq!(twice.field.as_deref(), Some("text"));
    assert_eq!(twice.reason, Reason::Repeated("pt-BR".to_owned()));

    let too_many = Reason::News(BadNews::Paragraphs { most: 5 });
    let none = wrong("[\"{$score}.\"]", "[]");
    assert_eq!(none.field.as_deref(), Some("text.en.body"));
    assert_eq!(none.reason, too_many);
    let paragraphs = |count| format!("[{}]", vec!["\"x\""; count].join(", "));
    let long = NEWS.replace("[\"{$score}.\"]", &paragraphs(5));
    assert!(with(&long).load(&["base"]).is_ok());
    assert_eq!(wrong("[\"{$score}.\"]", &paragraphs(6)).reason, too_many);
}

#[test]
fn a_portal_writes_something() {
    assert_eq!(wrong("[Results, Awards]", "[]").reason, Reason::Empty);
}

#[test]
fn a_scene_is_wide_and_only_results_have_events() {
    let problem = wrong("kind: Results, event", "kind: Awards, event");
    assert_eq!(problem.reason, Reason::News(BadNews::EventWithoutMatch));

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
        (
            "{$winner} again",
            &long[..101],
            Rule::Headline { most: 100 },
        ),
        (
            "That is {$streak}.",
            &long[..161],
            Rule::About { most: 160 },
        ),
        ("{$score}.", &long, Rule::Paragraph { most: 500 }),
        ("\"en\"", "\"EN\"", Rule::Locale),
        (
            "portals: {\"portal:menos",
            "portals: {\"Menos",
            Rule::PortalId,
        ),
        ("scene:arena", "Arena", Rule::SceneId),
        ("story:again", "Again", Rule::StoryId),
    ];
    for (good, bad, rule) in cases {
        let found = bad
            .trim_start_matches("portals: {")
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
