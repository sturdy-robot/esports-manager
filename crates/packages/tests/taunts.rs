// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reads what the news needs for a player who provokes a rival.

#[cfg(test)]
#[expect(dead_code, reason = "each test file uses a part of it")]
mod disk;

use app::{BadNews, NewsFact, Problem, Reason, Rule};
use domain::{Gap, Place as Part, ShortQuote, Subject, Voice};

use disk::{Disk, changed, fact, locale};

const NEWS: &str = r#"(
  portals: {"portal:bode": (name: "Bode", writes: [Interviews])},
  excerpts: {
    "excerpt:title": (portal: "portal:bode", part: TauntTitle, text: {"en": "{$speaker}: {$said}"}),
    "excerpt:summary": (portal: "portal:bode", part: TauntSummary, text: {"en": "On {$weekday}."}),
    "excerpt:opening": (
      portal: "portal:bode",
      part: Opening,
      text: {"en": "{$speaker_team} play {$target_team}."},
    ),
    "excerpt:talks": (portal: "portal:bode", part: TalkerSays, text: {"en": "{$speaker}:"}),
    "excerpt:answers": (
      portal: "portal:bode",
      part: TargetSays,
      text: {"en": "{$speaker} on {$target}:"},
    ),
    "excerpt:record": (
      portal: "portal:bode",
      part: Record,
      when: [TalkerWon(3)],
      unless: [BeforeFinal],
      text: {"en": "That is {$streak} in a row."},
    ),
  },
  quotes: {
    "quote:provokes": (
      by: Talker,
      when: [AboutPlayer],
      text: {"en": "{$target} is easy. I am better."},
      short: {"en": "I am better"},
    ),
    "quote:replies": (by: Target, unless: [AboutTeam], text: {"en": "Ask {$target} again."}),
  },
)"#;

fn with(news: &str) -> Disk {
    Disk::with_base().write("base/news.ron", news)
}

/// What is wrong after changing one part of a good file.
fn wrong(good: &str, bad: &str) -> Problem {
    with(&changed(NEWS, good, bad)).problem()
}

const fn news(reason: BadNews) -> Reason {
    Reason::News(reason)
}

// spec: PKGE-040
#[test]
fn a_package_has_words_for_trash_talk() {
    let news = with(NEWS).load(&["base"]).unwrap().news;
    let rule = |id: &str| &news.excerpts[&format!("excerpt:{id}").parse().unwrap()].rule;
    let all = ["title", "summary", "opening", "talks", "answers", "record"];
    assert_eq!(all.map(|id| rule(id).place), Part::ALL[7..]);
    let run = fact("TalkerWon", Some(3));
    assert_eq!(rule("record").subject, Subject::Facts(vec![run]));
    assert_eq!(rule("record").unless, [fact("BeforeFinal", None)]);

    let quote = |id: &str| &news.quotes[&format!("quote:{id}").parse().unwrap()];
    let provokes = quote("provokes");
    assert_eq!(provokes.rule.voice, Voice::Talker);
    let short = provokes.short.as_ref().unwrap().get(&locale("en"));
    assert_eq!(short, ShortQuote::new("I am better").as_ref());
    let replies = quote("replies");
    assert_eq!(replies.rule.voice, Voice::Target);
    assert_eq!(replies.short, None);
}

#[test]
fn every_fact_about_trash_talk_is_read() {
    let all = NewsFact::names().filter_map(|name| {
        let plain = NewsFact::named(name, None).map(|fact| (name.to_owned(), fact));
        let (written, fact) = plain.unwrap_or_else(|_| (format!("{name}(7)"), fact(name, Some(7))));
        fact.is_trash_talk().then_some((written, fact))
    });
    let mut count = 0;
    for (written, fact) in all {
        let text = NEWS.replace("unless: [BeforeFinal]", &format!("unless: [{written}]"));
        let news = with(&text).load(&["base"]).unwrap().news;
        let record = &news.excerpts[&"excerpt:record".parse().unwrap()];
        assert_eq!(record.rule.unless, [fact], "{written}");
        count += 1;
    }
    assert_eq!(count, 10);
}

// spec: PKGE-040
#[test]
fn before_and_after_a_match_never_mix() {
    let other = |good: &str, bad: &str, (field, fact): (&str, &str)| {
        let problem = wrong(good, bad);
        assert_eq!(problem.field.as_deref(), Some(field), "{bad}");
        assert_eq!(problem.reason, news(BadNews::OtherMoment(fact.to_owned())));
    };
    other("when: [TalkerWon(3)]", "when: [Sweep]", ("when", "Sweep"));
    other("[BeforeFinal]", "[Upset]", ("unless", "Upset"));
    other("[AboutPlayer]", "[GreatDay]", ("when", "GreatDay"));
    other("[AboutTeam]", "[Final]", ("unless", "Final"));
    let detail = "part: Detail,\n      when";
    other(
        "part: Record,\n      when",
        detail,
        ("when", "TalkerWon(3)"),
    );
    other("by: Target", "by: Winner", ("unless", "AboutTeam"));

    // A storyline and a scene are about a result.
    let scene = r#"portals: {"portal:bode""#;
    let storylines = r#"storylines: {"storyline:a": (size: Big, facts: [AboutTeam])}, "#;
    let problem = wrong(scene, &format!("{storylines}{scene}"));
    let about_team = news(BadNews::OtherMoment("AboutTeam".to_owned()));
    assert_eq!(problem.reason, about_team);
    let storylines = r#"storylines: {"storyline:a": (size: Big, facts: [Upset])}, "#;
    let both = NEWS.replace(scene, &format!("{storylines}{scene}"));
    let both = both.replace("when: [TalkerWon(3)]", r#"storyline: "storyline:a""#);
    let problem = with(&both).problem();
    assert_eq!(problem.field.as_deref(), Some("storyline"));
    assert_eq!(problem.reason, news(BadNews::TwoSubjects));
}

#[test]
fn a_scene_is_about_a_result() {
    let drawing = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 400"/>"#;
    let scene = r#"(scenes: {"scene:a": (picture: "a.svg", kind: Results, when: [AboutTeam])})"#;
    let problem = Disk::with_base()
        .write("base/a.svg", drawing)
        .write("base/a.ron", scene)
        .problem();
    let reason = BadNews::OtherMoment("AboutTeam".to_owned());
    assert_eq!(problem.reason, news(reason));
}

// spec: PKGE-041
#[test]
fn a_provocation_has_a_few_words_for_a_title() {
    let short = "      short: {\"en\": \"I am better\"},\n";
    let wrong_short = |bad: &str| {
        let problem = wrong(short, bad);
        assert_eq!(problem.field.as_deref(), Some("short"), "{bad}");
        problem.reason
    };
    let not_in_quote = || news(BadNews::NotInQuote);
    assert_eq!(wrong_short(""), not_in_quote());
    assert_eq!(
        wrong_short("short: {\"en\": \"I am great\"},"),
        not_in_quote()
    );
    assert_eq!(
        wrong_short("short: {\"ko\": \"I am better\"},"),
        not_in_quote()
    );
    let too_many = "short: {\"en\": \"I am better\", \"ko\": \"I am better\"},";
    assert_eq!(wrong_short(too_many), not_in_quote());

    // The game fills in a name, and chooses between words.
    let quote = "text: {\"en\": \"{$target} is easy. I am better.\"},\n      short: {\"en\": \"I am better\"}";
    for (text, short) in [
        ("{$target} is easy.", "{$target} is easy"),
        ("{I am better/I win}, {$target}.", "I am better"),
        ("{$target} {is/was} easy.", "is/was} easy"),
    ] {
        let problem = wrong(
            quote,
            &format!("text: {{\"en\": \"{text}\"}}, short: {{\"en\": \"{short}\"}}"),
        );
        assert_eq!(problem.reason, not_in_quote(), "{text}");
    }

    let answer = wrong(
        "text: {\"en\": \"Ask {$target} again.\"}",
        "text: {\"en\": \"Ask again.\"}, short: {\"en\": \"Ask\"}",
    );
    assert_eq!(answer.field.as_deref(), Some("short"));
    assert_eq!(answer.reason, not_in_quote());

    let long = "a".repeat(61);
    let with_long = NEWS
        .replace("I am better.", &long)
        .replace("I am better", &long);
    let problem = with(&with_long).problem();
    assert_eq!(problem.field.as_deref(), Some("short.en"));
    let (rule, found) = (Rule::Headline { most: 60 }, long);
    assert_eq!(problem.reason, Reason::NotAllowed { rule, found });
}

#[test]
fn each_text_knows_its_own_names() {
    let refused = |good: &str, bad: &str| {
        let Reason::UnknownOption { found, known } = wrong(good, bad).reason else {
            panic!("{bad}");
        };
        assert!(!known.contains(&found));
        found
    };
    // Only a title has the few words of the quote, and nobody has won yet.
    assert_eq!(refused("On {$weekday}.", "{$said}"), "{$said}");
    assert_eq!(refused("On {$weekday}.", "{$winner}"), "{$winner}");
    assert_eq!(refused("is easy", "{$streak}"), "{$streak}");
    // Someone who talks about a team may have nobody in mind.
    let about_team = "On {$target}.";
    assert_eq!(refused("On {$weekday}.", about_team), "{$target}");
    let teams = NEWS.replace("On {$weekday}.", "On {$target_team} in {$league}.");
    assert!(with(&teams).load(&["base"]).is_ok());

    let nobody = wrong("{$speaker} on {$target}:", "On {$target}:");
    let (names, language) = (vec![Gap::SPEAKER.to_string()], "en".to_owned());
    let reason = BadNews::MissingNames { names, language };
    assert_eq!(nobody.reason, news(reason));
}

// spec: PKGE-042
#[test]
fn a_portal_can_write_about_every_provocation() {
    let cases = [
        ("TauntTitle", "TauntTitle"),
        ("TauntSummary", "TauntSummary"),
        ("Opening", "Opening"),
        ("TalkerSays", "TalkerSays"),
    ];
    let missing = |text: &str, part: &str| {
        let problem = with(text).problem();
        let (portal, part) = ("portal:bode".to_owned(), part.to_owned());
        assert_eq!(problem.reason, news(BadNews::NoPart { portal, part }));
    };
    for (part, name) in cases {
        let part = format!("part: {part},");
        let only = |fact: &str| NEWS.replace(&part, &format!("{part} when: [{fact}],"));
        missing(&only("BeforeFinal"), name);
        missing(&only("AboutPlayer"), name);
        missing(&only("AboutTeam"), name);
    }
    // One about a player and one about a team are enough.
    let title = r#""excerpt:title": (portal: "portal:bode", part: TauntTitle, "#;
    let about = |id: &str, rule: &str| {
        format!(r#""excerpt:{id}": (portal: "portal:bode", part: TauntTitle, {rule}"#)
    };
    let both = |second: &str| {
        let text = r#"text: {"en": "x"}), "#;
        let player = about("player", &format!("when: [AboutPlayer], {text}"));
        NEWS.replace(title, &format!("{player}{}", about("title", second)))
    };
    assert!(with(&both("when: [AboutTeam], ")).load(&["base"]).is_ok());
    missing(
        &both("when: [AboutTeam], unless: [BeforeFinal], "),
        "TauntTitle",
    );

    // Each of the six excerpts has the problem.
    let problems = with(&NEWS.replace("[Interviews]", "[Rumours]")).problems(&["base"]);
    let reason = BadNews::OtherPortal {
        portal: "portal:bode".to_owned(),
        kind: "Interviews".to_owned(),
        writes: vec!["Rumours".to_owned()],
    };
    assert_eq!(problems.len(), 6);
    let reason = news(reason);
    assert!(problems.iter().all(|problem| problem.reason == reason));
}

/// The portal of `NEWS` with a second set of parts, for after a win.
fn with_after_win(change: impl Fn(&str, String) -> String) -> String {
    let parts = [
        ("TauntTitle", "{$speaker}: {$said}"),
        ("TauntSummary", "On {$weekday}."),
        ("Opening", "{$speaker_team} beat {$target_team} {$score}."),
        ("TalkerSays", "{$speaker}:"),
    ];
    let all = parts.iter().map(|(part, text)| {
        let one = format!(
            r#""excerpt:won_{part}": (portal: "portal:bode", part: {part}, when: [JustWon], text: {{"en": "{text}"}}), "#
        );
        change(part, one.to_lowercase().replace(
            &format!("part: {}, when: [justwon]", part.to_lowercase()),
            &format!("part: {part}, when: [JustWon]"),
        ))
    });
    let start = "  excerpts: {\n";
    NEWS.replace(start, &format!("{start}{}", all.collect::<String>()))
}

// spec: PKGE-043
#[test]
fn a_portal_with_words_for_after_a_win_has_all_of_them() {
    let load = |text: &str| with(text).load(&["base"]);
    assert!(load(&with_after_win(|_, one| one)).is_ok());
    for wanted in ["TauntTitle", "TauntSummary", "Opening", "TalkerSays"] {
        let missing = |text: &str| {
            let problem = with(text).problem();
            let (portal, part) = ("portal:bode".to_owned(), wanted.to_owned());
            assert_eq!(
                problem.reason,
                news(BadNews::NoPartAfterWin { portal, part })
            );
        };
        let changed = |to: &str| {
            with_after_win(|part, one| {
                if part == wanted {
                    one.replace("when: [JustWon]", to)
                } else {
                    one
                }
            })
        };
        missing(&with_after_win(|part, one| {
            if part == wanted { String::new() } else { one }
        }));
        missing(&changed("when: [JustWon, AboutPlayer]"));
        missing(&changed("when: [JustWon], unless: [AboutTeam]"));
        // Not every win is one in the final.
        missing(&changed("when: [JustWonTitle]"));
    }
    // One for after a win doesn't help before a match.
    let all = with_after_win(|_, one| one);
    let before = "part: Opening,\n";
    let only_after = all.replace(before, "part: Opening, when: [JustWon],\n");
    let (portal, part) = ("portal:bode".to_owned(), "Opening".to_owned());
    let problem = with(&only_after).problem();
    assert_eq!(problem.reason, news(BadNews::NoPart { portal, part }));
    // One about a player and one about a team are enough.
    let both = with_after_win(|part, one| {
        if part != "TauntTitle" {
            return one;
        }
        let about = |fact: &str, id: &str| {
            let one = one.replace("when: [JustWon]", &format!("when: [JustWon, {fact}]"));
            one.replace("won_taunttitle", id)
        };
        about("AboutPlayer", "won_player") + &about("AboutTeam", "won_team")
    });
    assert!(load(&both).is_ok());
}
