// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::slice::from_ref;

use domain::{
    BestOf, Chance, Date, Effect, Match, MatchEvent, NewsKind, Occasion, Scene, Score, days_later,
};

use super::{AboutMatch, Article, NewsChoices, about_matches, at_night};
use crate::results::{DayResult, GameRecords};
use crate::save::fake::OneTeam;
use crate::test_world::career::{career, id};
use crate::test_world::played_cup::{self, Game, TEAMS};
use crate::test_world::{key, league};
use crate::{DueMatch, go_on, play_match};

const TODAY: &str = "2027-01-23";

fn today() -> Date {
    TODAY.parse().unwrap()
}

/// One story for each event, with its name, and a joke.
fn choices() -> NewsChoices {
    let about = |event| Occasion::Match {
        event,
        is_harsh: false,
    };
    let story = |name: String, when| (format!("story:{name}").parse().unwrap(), (when, None));
    let events = MatchEvent::ALL.map(|event| story(name(event), about(event)));
    let scene = |name: &str, scene| (format!("scene:{name}").parse().unwrap(), (scene, None));
    NewsChoices {
        stories: events
            .into_iter()
            .chain([story("joke".to_owned(), Occasion::Anytime)])
            .collect(),
        scenes: BTreeMap::from([
            scene("arena", Scene::Of(NewsKind::Results)),
            scene("desk", Scene::Of(NewsKind::Results)),
            scene("bush", Scene::Of(NewsKind::Satire)),
        ]),
        last_article: 0,
    }
}

fn name(event: MatchEvent) -> String {
    format!("{event:?}").to_lowercase()
}

/// Our team and two others in a cup. The matches before today are in `games`.
fn save(games: &[Game<'_>]) -> OneTeam {
    let mut save = played_cup::save(league(TEAMS, 2, 1), games);
    let past = save.matches.values().flatten().rev();
    save.results = past
        .filter_map(|one| Some((one.game.clone(), one.score?)))
        .collect();
    save.news = choices();
    save
}

/// A match of today, with the chance of its first team.
fn result(first: &str, second: &str, games: (u8, u8), chance: u32) -> DayResult {
    let most = if games.0.max(games.1) == 1 { 1 } else { 3 };
    let best_of = BestOf::new(most).unwrap();
    let game = Match {
        date: today(),
        best_of,
        teams: (
            format!("team:{first}").parse().unwrap(),
            format!("team:{second}").parse().unwrap(),
        ),
    };
    DayResult {
        due: DueMatch {
            id: id("cup", 9),
            game,
        },
        score: Score::new(best_of, games.0, games.1).unwrap(),
        chance: Chance::out_of_1000(chance),
        games: GameRecords::Moba(Vec::new()),
    }
}

fn written(save: &mut OneTeam, results: &[DayResult]) -> Vec<Article> {
    about_matches(save, today(), results).unwrap()
}

/// The names of the stories about today's matches.
fn told(save: &mut OneTeam, results: &[DayResult]) -> Vec<String> {
    let articles = written(save, results);
    articles.iter().map(|one| one.story.to_string()).collect()
}

// spec: NEWS-011
#[test]
fn the_users_match_gets_an_article() {
    let lost = result("strong", "us", (2, 1), 600);
    let articles = written(&mut save(&[]), &[lost]);
    let [article] = &articles[..] else {
        panic!("{articles:?}");
    };
    assert_eq!(article.day, today());
    assert_eq!(article.story.to_string(), "story:close");
    let mut about = AboutMatch {
        tournament: "tournament:cup".parse().unwrap(),
        winner: "team:strong".parse().unwrap(),
        loser: "team:us".parse().unwrap(),
        games: (2, 1),
        is_winner_second: false,
        streak: None,
    };
    assert_eq!(article.about.as_ref(), Some(&about));

    // The same match, listed the other way around.
    about.is_winner_second = true;
    let won = result("us", "strong", (1, 2), 400);
    let other_way = written(&mut save(&[]), &[won]);
    assert_eq!(other_way[0].about, Some(about));
    assert_eq!(other_way[0].story, article.story);
}

// spec: NEWS-012
#[test]
fn only_the_most_surprising_other_match_gets_an_article() {
    let others = [
        result("strong", "weak", (1, 0), 700),
        result("weak", "strong", (0, 1), 550),
        result("weak", "strong", (1, 0), 300),
    ];
    let articles = written(&mut save(&[]), &others);
    assert_eq!(articles.len(), 1);
    assert_eq!(articles[0].story.to_string(), "story:upset");
    let winner = articles[0].about.as_ref().map(|about| &about.winner);
    assert_eq!(winner, Some(&"team:weak".parse().unwrap()));

    let [one, _, upset] = others;
    let ours = result("us", "weak", (1, 0), 600);
    let both = told(&mut save(&[]), &[one, ours, upset]);
    // The last one is the newest, so it leads the news.
    assert_eq!(both, ["story:upset", "story:win"]);
}

#[test]
fn other_leagues_are_not_in_the_news() {
    let mut elsewhere = result("weak", "strong", (1, 0), 300);
    elsewhere.due.id = id("other", 1);
    assert_eq!(written(&mut save(&[]), &[elsewhere]), []);
}

const WON: [Game<'_>; 3] = [
    ("2027-01-16", "team:weak", "team:us", Some((0, 1))),
    ("2027-01-17", "team:us", "team:strong", Some((1, 0))),
    ("2027-01-18", "team:weak", "team:strong", Some((0, 1))),
];

#[test]
fn a_streak_counts_todays_match() {
    let streak = |games, result| {
        let articles = written(&mut save(games), &[result]);
        let about = articles[0].about.as_ref().unwrap();
        (articles[0].story.to_string(), about.streak)
    };
    let third = result("us", "strong", (1, 0), 600);
    let winning = ("story:winningstreak".to_owned(), Some(3));
    assert_eq!(streak(&WON, third.clone()), winning);
    assert_eq!(streak(&WON[1..], third).1, None);

    // Our team lost in between, so weak has the only streak.
    let broken = [
        WON[0],
        ("2027-01-17", "team:us", "team:weak", Some((1, 0))),
        ("2027-01-18", "team:strong", "team:us", Some((1, 0))),
    ];
    let ended = result("us", "weak", (1, 0), 600);
    let losing = ("story:losingstreak".to_owned(), Some(3));
    assert_eq!(streak(&broken, ended), losing);
}

#[test]
fn a_leader_has_played_three_matches() {
    let before = [
        ("2027-01-16", "team:us", "team:weak", Some((1, 0))),
        ("2027-01-17", "team:us", "team:strong", Some((0, 1))),
        ("2027-01-18", "team:strong", "team:weak", Some((0, 1))),
    ];
    let won = result("us", "weak", (1, 0), 600);
    assert_eq!(told(&mut save(&before), from_ref(&won)), ["story:leader"]);
    assert_eq!(told(&mut save(&before[1..]), from_ref(&won)), ["story:win"]);

    // Today's other match counts too. With it, strong has the same record, and
    // it won against us.
    let mut passed = [won.clone(), result("strong", "weak", (1, 0), 600)];
    passed[1].due.id.number = 10;
    assert_eq!(told(&mut save(&before), &passed)[1], "story:win");

    let mut elsewhere = save(&before);
    elsewhere.tournaments.clear();
    assert_eq!(told(&mut elsewhere, from_ref(&won)), ["story:win"]);
    let mut of_another_stage = won;
    of_another_stage.due.id.stage = key("final");
    let told = told(&mut save(&before), &[of_another_stage]);
    assert_eq!(told, ["story:win"]);
}

// spec: NEWS-014
#[test]
fn only_harsher_news_is_harsh_on_the_users_team() {
    let with_harsh = |effects: &[Effect], result: DayResult| {
        let mut save = save(&[]);
        save.effects = effects.iter().copied().collect();
        let harsh = Occasion::Match {
            event: MatchEvent::Win,
            is_harsh: true,
        };
        let id = "story:harsh".parse().unwrap();
        // Only a user who gets it on purpose sees it before the others.
        save.news.stories.insert(id, (harsh, Some(1)));
        told(&mut save, &[result])
    };
    let lost = || result("strong", "us", (1, 0), 600);
    let won = || result("us", "strong", (1, 0), 600);
    let background = [Effect::HarsherNews];
    assert_eq!(with_harsh(&background, lost()), ["story:harsh"]);
    assert_eq!(with_harsh(&[], lost()), ["story:win"]);
    assert_eq!(with_harsh(&background, won()), ["story:win"]);
    let mut next_season = lost();
    next_season.due.id.season = 2;
    assert_eq!(with_harsh(&background, next_season), ["story:win"]);
}

#[test]
fn nobody_is_harsh_by_accident() {
    let mut save = save(&[]);
    let harsh = Occasion::Match {
        event: MatchEvent::Win,
        is_harsh: true,
    };
    save.news.stories = [("story:harsh".parse().unwrap(), (harsh, None))].into();
    let ours = result("strong", "us", (1, 0), 600);
    let other = result("strong", "weak", (1, 0), 600);
    let articles = written(&mut save, &[ours, other]);
    assert_eq!(articles.len(), 1);
    let loser = articles[0].about.as_ref().map(|about| &about.loser);
    assert_eq!(loser, Some(&"team:weak".parse().unwrap()));
}

#[test]
fn articles_of_one_day_take_turns() {
    let day = [
        result("us", "weak", (1, 0), 600),
        result("strong", "weak", (1, 0), 600),
    ];
    // The last article had the arena, so the first one today has the desk. Then
    // the arena is the older of the two.
    for days in 1..9 {
        let date = days_later(today(), days);
        let mut save = save(&[]);
        save.news.last_article = 4;
        let arena = save.news.scenes.get_mut(&"scene:arena".parse().unwrap());
        arena.unwrap().1 = Some(4);
        let articles = about_matches(&mut save, date, &day).unwrap();
        let scenes: Vec<String> = articles
            .iter()
            .filter_map(|one| one.scene.as_ref().map(ToString::to_string))
            .collect();
        assert_eq!(scenes, ["scene:desk", "scene:arena"]);
    }
}

#[test]
fn a_world_without_stories_has_no_news() {
    let mut save = save(&[]);
    save.news = NewsChoices::default();
    let won = result("us", "weak", (1, 0), 600);
    for day in ["2027-01-23", "2027-01-24", "2027-01-25", "2027-01-26"] {
        let day = day.parse().unwrap();
        let articles = at_night(&mut save, day, from_ref(&won));
        assert_eq!(articles.unwrap(), []);
    }
}

#[test]
fn satire_comes_about_once_a_week() {
    let mut save = save(&[]);
    let mut day = today();
    let mut jokes = 0;
    for _ in 0..365 {
        for article in at_night(&mut save, day, &[]).unwrap() {
            assert_eq!(article.story.to_string(), "story:joke");
            assert_eq!(article.scene, Some("scene:bush".parse().unwrap()));
            assert_eq!((article.about, article.day), (None, day));
            jokes += 1;
        }
        day = day.tomorrow().unwrap();
    }
    assert!((35..70).contains(&jokes), "{jokes}");
}

/// A mod that adds stories must not change who wins, or how players feel.
#[test]
fn the_news_changes_nothing_else() {
    let season = |news: NewsChoices| {
        let matches = ["2027-02-10 us strong", "2027-02-13 us weak"];
        let career = career(&matches);
        career.save.borrow_mut().news = news;
        for _ in 0..3 {
            play_match(&career).unwrap();
            go_on(&career, &[]).unwrap();
        }
        career.steps.into_inner()
    };
    let (with, without) = (season(choices()), season(NewsChoices::default()));
    let articles: Vec<usize> = with.iter().map(|step| step.articles.len()).collect();
    assert!(articles.iter().sum::<usize>() >= 2, "{articles:?}");
    for (one, other) in with.iter().zip(&without) {
        assert_eq!(other.articles, []);
        assert_eq!(one.results, other.results);
        assert_eq!(one.morale, other.morale);
        assert_eq!(one.asked, other.asked);
    }
}

#[test]
fn time_that_runs_brings_jokes() {
    let career = career(&["2027-04-10 us weak"]);
    career.save.borrow_mut().news = choices();
    go_on(&career, &[]).unwrap();
    let steps = career.steps.into_inner();
    assert_eq!(steps.len(), 59);
    let jokes = steps.iter().flat_map(|step| &step.articles);
    let stories: Vec<String> = jokes.map(|one| one.story.to_string()).collect();
    assert!((3..=16).contains(&stories.len()), "{stories:?}");
    assert!(stories.iter().all(|story| story == "story:joke"));
}
