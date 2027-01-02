// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod record;

use std::collections::BTreeSet;

use domain::{
    Available, AvailableQuote, Date, Gap, NewsKind, Place, PlayerId, QuoteRule, Reaction, Rule,
    Scene, Subject, TauntFact, TeamFact, Voice,
};

use super::{AboutTaunt, at_night};
use crate::feelings::Feelings;
use crate::results::{DayResult, GameRecords};
use crate::save::fake::{OneTeam, personality};
use crate::test_world::career::id;
use crate::test_world::played_cup::{self, Game, TEAMS};
use crate::test_world::{content, key, knockout, league, player};
use crate::{
    Article, ArticleContent, DueMatch, KeptMatch, MatchId, NewsChoices, NewsFact, TauntArticle,
    UsedExcerpt, Value, go_on,
};

const TODAY: &str = "2027-01-23";

fn today() -> Date {
    TODAY.parse().unwrap()
}

/// What a portal has for an article: a title, a summary, an opening, and someone
/// who says something. Each place has an excerpt with its name.
const PLACES: [(&str, Place, &[Gap]); 6] = [
    ("title", Place::TauntTitle, &[Gap::SAID, Gap::SPEAKER]),
    ("summary", Place::TauntSummary, &[Gap::WEEKDAY, Gap::LEAGUE]),
    (
        "opening",
        Place::Opening,
        &[Gap::SPEAKER_TEAM, Gap::TARGET_TEAM],
    ),
    (
        "talks",
        Place::TalkerSays,
        &[Gap::SPEAKER, Gap::SPEAKER_ROLE],
    ),
    (
        "answers",
        Place::TargetSays,
        &[Gap::SPEAKER, Gap::TARGET_ROLE],
    ),
    ("record", Place::Record, &[Gap::SPEAKER_TEAM]),
];

fn choices() -> NewsChoices {
    let portal = || "portal:site".parse().unwrap();
    let mut choices = NewsChoices {
        portals: [(portal(), None)].into(),
        scenes: [NewsKind::Results, NewsKind::Interviews]
            .map(|kind| {
                let when = Vec::new();
                let id = format!("scene:{kind:?}").to_lowercase();
                (id.parse().unwrap(), (Scene { kind, when }, None))
            })
            .into(),
        ..NewsChoices::default()
    };
    for (name, place, gaps) in PLACES {
        let subject = if place == Place::Record {
            Subject::Facts(vec![NewsFact::Taunt(TauntFact::TalkerLostLast)])
        } else {
            Subject::Any
        };
        let one = Available {
            rule: Rule {
                portal: portal(),
                place,
                subject,
                unless: Vec::new(),
                side: None,
                is_harsh: false,
            },
            gaps: gaps.iter().copied().collect(),
            last_used: None,
        };
        let id = format!("excerpt:{name}").parse().unwrap();
        choices.excerpts.insert(id, one);
    }
    for (name, voice) in [("taunt", Voice::Talker), ("answer", Voice::Target)] {
        let one = AvailableQuote {
            rule: QuoteRule {
                voice,
                nature: None,
                when: Vec::new(),
                unless: Vec::new(),
            },
            gaps: [Gap::TARGET_TEAM].into(),
            last_used: None,
        };
        let id = format!("quote:{name}").parse().unwrap();
        choices.quotes.insert(id, one);
    }
    choices
}

/// Three teams in a league, with a mid laner each. A game without a score is still
/// to come.
fn save(games: &[Game<'_>]) -> OneTeam {
    let mut save = played_cup::save(league(TEAMS, 2, 1), games);
    save.content = content([
        ("player:ana", player("Ana", "2006-03-14", "team:us", 70)),
        ("player:bia", player("Bia", "2006-03-14", "team:strong", 70)),
        ("player:caio", player("Caio", "2006-03-14", "team:weak", 70)),
    ]);
    save.news = choices();
    with_due(save)
}

/// Everything without a score is still to come.
fn with_due(mut save: OneTeam) -> OneTeam {
    let matches = save.matches[&key("one")].iter();
    let next = matches.filter(|one| one.score.is_none());
    save.due = next
        .map(|one| DueMatch {
            id: match_id(one),
            game: one.game.clone(),
        })
        .collect();
    save
}

fn match_id(one: &KeptMatch) -> MatchId {
    MatchId {
        stage: one.stage.clone(),
        ..id("cup", one.number)
    }
}

/// Our team plays the strong one in two days.
const NEXT: Game<'_> = ("2027-01-25", "team:strong", "team:us", None);

/// What people say on many nights that only differ in their luck.
fn nights(save: &mut OneTeam, results: &[DayResult]) -> Vec<TauntArticle> {
    let mut all = Vec::new();
    for seed in 0..150 {
        save.seed = seed;
        let mut feelings = Feelings::read(save).unwrap();
        let articles = at_night(save, today(), results, &mut feelings).unwrap();
        all.extend(articles.into_iter().map(taunt));
    }
    all
}

fn taunt(article: Article) -> TauntArticle {
    let ArticleContent::Taunt(taunt) = article.content else {
        panic!("{article:?}");
    };
    taunt
}

/// Everyone who talked, without their type.
fn talkers(all: &[TauntArticle]) -> BTreeSet<String> {
    let names = all.iter().map(|one| one.about.talker.0.to_string());
    names
        .map(|name| name.trim_start_matches("player:").to_owned())
        .collect()
}

fn excerpt<'a>(article: &'a TauntArticle, name: &str) -> Option<&'a UsedExcerpt> {
    let id = format!("excerpt:{name}").parse().unwrap();
    article.excerpts.iter().find(|one| one.id == id)
}

fn name(player: &str) -> PlayerId {
    format!("player:{player}").parse().unwrap()
}

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn someone_provokes_the_one_they_play_against() {
    let mut save = save(&[NEXT]);
    let all = nights(&mut save, &[]);
    // Three nights of this week could have it, so it is every third one.
    assert!((35..65).contains(&all.len()), "{}", all.len());
    assert_eq!(talkers(&all), set(&["ana", "bia"]));
    for article in &all {
        let AboutTaunt {
            next,
            talker,
            rival,
            is_talker_second,
            ..
        } = &article.about;
        assert_eq!(*next, id("cup", 1));
        let (ana, bia) = (
            (name("ana"), "team:us".parse().unwrap()),
            (name("bia"), "team:strong".parse().unwrap()),
        );
        let sides = if *is_talker_second {
            (ana, bia)
        } else {
            (bia, ana)
        };
        assert_eq!((talker.clone(), rival.clone()), sides);
    }
}

// spec: PRES-009
#[test]
fn nobody_talks_when_nothing_is_ahead() {
    let far = ("2027-01-27", "team:strong", "team:us", None);
    assert_eq!(nights(&mut save(&[far]), &[]), []);
    assert_eq!(nights(&mut save(&[]), &[]), []);
    let near = ("2027-01-26", "team:strong", "team:us", None);
    assert_ne!(nights(&mut save(&[near]), &[]), []);
}

#[test]
fn nobody_talks_about_a_team_that_they_met_today() {
    let mut save = save(&[
        ("2027-01-23", "team:us", "team:strong", None),
        NEXT,
        ("2027-01-25", "team:weak", "team:us", None),
    ]);
    let game = save.due.remove(0);
    let result = DayResult {
        score: domain::Score::new(game.game.best_of, 1, 0).unwrap(),
        chance: domain::Chance::out_of_1000(500),
        games: GameRecords::Moba(Vec::new()),
        due: game,
    };
    let all = nights(&mut save, &[result]);
    assert_eq!(talkers(&all), set(&["ana", "caio"]));
}

#[test]
fn only_the_users_leagues_are_heard() {
    let mut save = save(&[NEXT]);
    save.now.team = "team:elsewhere".parse().unwrap();
    assert_eq!(nights(&mut save, &[]), []);
}

// spec: PRES-008
#[test]
fn a_quiet_player_rarely_talks() {
    let mut save = save(&[NEXT]);
    save.personalities = [
        (name("ana"), personality([50, 50, 75, 50, 75, 50])),
        (name("bia"), personality([50, 50, 75, 50, 20, 50])),
    ]
    .into();
    let all = nights(&mut save, &[]);
    let quiet = all.iter().filter(|one| one.about.talker.0 == name("bia"));
    assert!(quiet.count() * 20 < all.len());
}

/// Ana provoked Bia this many days ago.
fn earlier(days: u8, talker: &str, rival: &str) -> (Date, AboutTaunt) {
    let team = |player: &str| {
        let team = if player == "ana" {
            "team:us"
        } else {
            "team:strong"
        };
        (name(player), team.parse().unwrap())
    };
    let about = AboutTaunt {
        next: id("cup", 9),
        talker: team(talker),
        rival: team(rival),
        is_about_team: false,
        is_talker_second: false,
        reaction: Reaction::Unmoved,
    };
    (domain::days_before(today(), days), about)
}

// spec: PRES-009
#[test]
fn nobody_does_it_again_too_soon() {
    let talk = |days, talker, rival| {
        let mut save = save(&[NEXT]);
        save.taunts = vec![earlier(days, talker, rival)];
        talkers(&nights(&mut save, &[]))
    };
    assert_eq!(talk(13, "ana", "bia"), set(&["bia"]));
    assert_eq!(talk(14, "ana", "bia"), set(&["ana", "bia"]));
    // Bia did it, and a teammate of hers was the target.
    assert_eq!(talk(6, "bia", "ana"), set(&["ana"]));
    let both = |days| {
        let mut save = save(&[NEXT]);
        save.taunts = vec![earlier(13, "bia", "ana"), earlier(days, "caio", "bia")];
        talkers(&nights(&mut save, &[]))
    };
    assert_eq!(both(6), set(&[]));
    assert_eq!(both(7), set(&["ana"]));
}

#[test]
fn each_gap_has_its_side() {
    let mut save = save(&[("2027-01-16", "team:us", "team:strong", Some((1, 0))), NEXT]);
    let all = nights(&mut save, &[]);
    let answered = all.iter().find(|one| excerpt(one, "answers").is_some());
    let article = answered.unwrap();
    let value = |name, gap: Gap| excerpt(article, name).unwrap().values[gap.as_str()].clone();
    let AboutTaunt { talker, rival, .. } = &article.about;
    let player = |(player, _): &(PlayerId, _)| Value::Player(player.clone());
    let team = |(_, team): &(_, domain::TeamId)| Value::Team(team.clone());
    assert_eq!(value("title", Gap::SPEAKER), player(talker));
    let quote = "quote:taunt".parse().unwrap();
    assert_eq!(value("title", Gap::SAID), Value::Said(quote));
    let monday = domain::Weekday::Monday;
    assert_eq!(value("summary", Gap::WEEKDAY), Value::Weekday(monday));
    // The article itself knows its league.
    let summary = &excerpt(article, "summary").unwrap().values;
    assert!(!summary.contains_key(Gap::LEAGUE.as_str()));
    assert_eq!(value("opening", Gap::SPEAKER_TEAM), team(talker));
    assert_eq!(value("talks", Gap::SPEAKER), player(talker));
    assert_eq!(value("talks", Gap::TARGET_TEAM), team(rival));
    assert!(matches!(value("talks", Gap::SPEAKER_ROLE), Value::Role(_)));
    // In an answer, the two are the other way round.
    assert_eq!(value("answers", Gap::SPEAKER), player(rival));
    assert_eq!(value("answers", Gap::TARGET), player(talker));
    assert_eq!(value("answers", Gap::TARGET_TEAM), team(talker));
    let has_record = |one: &&TauntArticle| excerpt(one, "record").is_some();
    let with_record: Vec<TauntArticle> = all.iter().filter(has_record).cloned().collect();
    assert_eq!(talkers(&with_record), set(&["bia"]));
}

/// Everyone whose morale isn't what it was.
fn changed(feelings: Feelings) -> Vec<PlayerId> {
    feelings.step(today()).morale.into_keys().collect()
}

#[test]
fn only_someone_who_is_hurt_feels_worse() {
    let mut save = save(&[NEXT]);
    let mut seen = BTreeSet::new();
    for seed in 0..150 {
        save.seed = seed;
        let mut feelings = Feelings::read(&mut save).unwrap();
        let articles = at_night(&mut save, today(), &[], &mut feelings).unwrap();
        if let Some(article) = articles.into_iter().next() {
            let AboutTaunt {
                rival, reaction, ..
            } = taunt(article).about;
            let changed = changed(feelings);
            let hurt = [rival.0];
            let expected: &[PlayerId] = if reaction == Reaction::Hurt {
                &hurt
            } else {
                &[]
            };
            assert_eq!(changed, expected);
            seen.insert(reaction);
        }
    }
    assert_eq!(seen.len(), 3);
}

#[test]
fn nobody_talks_without_a_portal_that_has_words() {
    let mut save = save(&[NEXT]);
    save.news.quotes.clear();
    for seed in 0..50 {
        save.seed = seed;
        let mut feelings = Feelings::read(&mut save).unwrap();
        assert_eq!(at_night(&mut save, today(), &[], &mut feelings), Ok(vec![]));
        assert_eq!(changed(feelings), []);
    }
}

#[test]
fn trash_talk_is_not_about_a_result() {
    let mut save = save(&[NEXT]);
    let title = save
        .news
        .excerpts
        .get_mut(&"excerpt:title".parse().unwrap());
    title.unwrap().rule.subject = Subject::Facts(vec![NewsFact::Team(TeamFact::Sweep)]);
    assert_eq!(nights(&mut save, &[]), []);
}

#[test]
fn time_that_runs_brings_trash_talk() {
    let brought = (0..30).any(|seed| {
        let career = crate::test_world::career::career(&[]);
        let mut with = save(&[NEXT]);
        with.seed = seed;
        *career.save.borrow_mut() = with;
        go_on(&career, &[]).unwrap();
        let steps = career.steps.borrow();
        let mut articles = steps.iter().flat_map(|step| &step.articles);
        articles.any(|one| matches!(one.content, ArticleContent::Taunt(_)) && one.day == today())
    });
    assert!(brought);
}
