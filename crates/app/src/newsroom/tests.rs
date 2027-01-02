// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod players;
mod quotes;
mod storylines;
mod table;
mod tone;
mod trash_talk;

use std::collections::{BTreeMap, BTreeSet};
use std::slice::from_ref;

use domain::{
    Available, AvailableQuote, BestOf, Chance, Date, Description, Effect, Gap, Mark, Match,
    NewsKind, Place, QuoteRule, RegionSide, Rule, Scene, Score, Size, Storyline, StorylineId,
    Subject, Voice, days_later,
};
use moba::{GameRecord, PlayerRecord, TeamRecord};

use super::{
    AboutMatch, Article, ArticleContent, MatchArticle, NewsChoices, Value, about_matches, at_night,
};
use crate::results::{DayResult, GameRecords};
use crate::save::fake::{OneTeam, personality};
use crate::test_world::career::{career, id};
use crate::test_world::played_cup::{self, Game, TEAMS};
use crate::test_world::{key, knockout, league, play_in, player, second_chance, third_chance};
use crate::{DueMatch, NewsFact, go_on, play_match};

const TODAY: &str = "2027-01-23";

fn today() -> Date {
    TODAY.parse().unwrap()
}

fn fact(name: &str) -> NewsFact {
    let plain = NewsFact::named(name, None);
    plain.or_else(|_| NewsFact::named(name, Some(3))).unwrap()
}

fn rule(place: Place, subject: Subject<NewsFact>) -> Rule<NewsFact> {
    Rule {
        portal: "portal:site".parse().unwrap(),
        place,
        subject,
        unless: Vec::new(),
        side: None,
        is_harsh: false,
    }
}

const fn unused(rule: Rule<NewsFact>, gaps: BTreeSet<Gap>) -> Available<NewsFact> {
    Available {
        rule,
        gaps,
        last_used: None,
    }
}

/// A storyline for each of these facts, with its size.
const STORYLINES: [(&str, Size, &str); 6] = [
    ("upset", Size::Huge, "Upset"),
    ("winning", Size::Big, "WinnerWon"),
    ("losing", Size::Big, "LoserLost"),
    ("leader", Size::Small, "WinnerFirst"),
    ("close", Size::Small, "LastGame"),
    ("title", Size::Huge, "Final"),
];

const fn scene_of(kind: NewsKind) -> Scene<NewsFact> {
    Scene {
        kind,
        when: Vec::new(),
    }
}

/// A site with words for any match, a title for each storyline and a joke.
fn choices() -> NewsChoices {
    let scene = |name: &str, scene| (format!("scene:{name}").parse().unwrap(), (scene, None));
    let mut choices = NewsChoices {
        portals: ["portal:site", "portal:jokes"]
            .map(|portal| (portal.parse().unwrap(), None))
            .into(),
        satire: [(
            "story:joke".parse().unwrap(),
            ("portal:jokes".parse().unwrap(), None),
        )]
        .into(),
        scenes: BTreeMap::from([
            scene("arena", scene_of(NewsKind::Results)),
            scene("desk", scene_of(NewsKind::Results)),
            scene("bush", scene_of(NewsKind::Satire)),
        ]),
        ..NewsChoices::default()
    };
    let teams = [Gap::WINNER, Gap::LOSER, Gap::SCORE];
    for (name, place) in [
        ("any", Place::Title),
        ("summary", Place::Summary),
        ("result", Place::Result),
    ] {
        add(&mut choices, name, rule(place, Subject::Any), &teams);
    }
    for (name, size, of) in STORYLINES {
        let id: StorylineId = format!("storyline:{name}").parse().unwrap();
        let storyline = Storyline::new(size, vec![fact(of)], BTreeSet::new());
        choices.storylines.insert(id.clone(), storyline.unwrap());
        let gaps: &[Gap] = if size == Size::Big {
            &[Gap::STREAK]
        } else {
            &[]
        };
        let title = rule(Place::Title, Subject::Storyline(id));
        add(&mut choices, name, title, gaps);
    }
    choices
}

fn add(choices: &mut NewsChoices, name: &str, rule: Rule<NewsFact>, gaps: &[Gap]) {
    let id = format!("excerpt:{name}").parse().unwrap();
    let one = unused(rule, gaps.iter().copied().collect());
    choices.excerpts.insert(id, one);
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
    about_matches(save, today(), results, &[]).unwrap()
}

fn of_match(article: &Article) -> &MatchArticle {
    let ArticleContent::Match(article) = &article.content else {
        panic!("{article:?}");
    };
    article
}

/// The names of the excerpts in an article.
fn names(article: &Article) -> Vec<String> {
    let excerpts = of_match(article).excerpts.iter();
    let name = |id: String| id.trim_start_matches("excerpt:").to_owned();
    excerpts.map(|one| name(one.id.to_string())).collect()
}

/// The titles of the articles about today's matches.
fn told(save: &mut OneTeam, results: &[DayResult]) -> Vec<String> {
    let articles = written(save, results);
    articles.iter().map(|one| names(one).remove(0)).collect()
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
    assert_eq!(article.portal.to_string(), "portal:site");
    assert_eq!(names(article), ["close", "summary", "result"]);
    let mut about = AboutMatch {
        tournament: "tournament:cup".parse().unwrap(),
        winner: "team:strong".parse().unwrap(),
        loser: "team:us".parse().unwrap(),
        games: (2, 1),
        is_winner_second: false,
    };
    assert_eq!(of_match(article).about, about);

    // The same match, listed the other way around.
    about.is_winner_second = true;
    let won = result("us", "strong", (1, 2), 400);
    let other_way = written(&mut save(&[]), &[won]);
    assert_eq!(of_match(&other_way[0]).about, about);
    assert_eq!(names(&other_way[0]), names(article));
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
    assert_eq!(names(&articles[0])[0], "upset");
    let winner = of_match(&articles[0]).about.winner.to_string();
    assert_eq!(winner, "team:weak");

    let [one, _, upset] = others;
    let ours = result("us", "weak", (1, 0), 600);
    let both = told(&mut save(&[]), &[one, ours, upset]);
    // The last one is the newest, so it leads the news.
    assert_eq!(both, ["upset", "any"]);
}

#[test]
fn other_leagues_are_not_in_the_news() {
    let mut elsewhere = result("weak", "strong", (1, 0), 300);
    elsewhere.due.id = id("other", 1);
    assert_eq!(written(&mut save(&[]), &[elsewhere]), []);
}

fn told_title(save: &mut OneTeam, result: &DayResult) -> String {
    told(save, from_ref(result)).remove(0)
}

/// Whether a title that needs this fact fits.
fn is_told(save: &mut OneTeam, result: &DayResult, (name, number): (&str, Option<i64>)) -> bool {
    let fact = NewsFact::named(name, number).unwrap();
    let rule = rule(Place::Title, Subject::Facts(vec![fact]));
    save.news.storylines.clear();
    add(&mut save.news, "special", rule, &[]);
    told_title(save, result) == "special"
}

fn line(name: &str, kills: u32, mark: Mark) -> PlayerRecord {
    PlayerRecord {
        player: format!("player:{name}").parse().unwrap(),
        kills,
        deaths: 2,
        assists: 5,
        multi_kill: (kills >= 9).then_some(5),
        mark,
    }
}

/// A game that the first team won, with two players in each.
fn game() -> GameRecord {
    let team = |players| TeamRecord {
        lead: None,
        players,
    };
    GameRecord {
        minutes: 30,
        has_first_won: true,
        teams: (
            team(vec![
                line("ana", 4, Mark::Good),
                line("bia", 9, Mark::Awesome),
            ]),
            team(vec![
                line("caio", 1, Mark::Terrible),
                line("davi", 3, Mark::Good),
            ]),
        ),
        bad_call: None,
    }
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
        let articles = about_matches(&mut save, date, &day, &[]).unwrap();
        let scenes: Vec<String> = articles
            .iter()
            .filter_map(|one| one.scene.as_ref().map(ToString::to_string))
            .collect();
        assert_eq!(scenes, ["scene:desk", "scene:arena"]);
    }
}

#[test]
fn a_world_without_words_has_no_news() {
    let mut save = save(&[]);
    save.news = NewsChoices::default();
    let won = result("us", "weak", (1, 0), 600);
    for day in ["2027-01-23", "2027-01-24", "2027-01-25", "2027-01-26"] {
        let day = day.parse().unwrap();
        let articles = at_night(&mut save, day, from_ref(&won), &[]);
        assert_eq!(articles.unwrap(), []);
    }
}

#[test]
fn satire_comes_about_once_a_week() {
    let mut save = save(&[]);
    let mut day = today();
    let mut jokes = 0;
    for _ in 0..365 {
        for article in at_night(&mut save, day, &[], &[]).unwrap() {
            let joke = ArticleContent::Satire("story:joke".parse().unwrap());
            assert_eq!((article.content, article.day), (joke, day));
            assert_eq!(article.portal.to_string(), "portal:jokes");
            assert_eq!(article.scene, Some("scene:bush".parse().unwrap()));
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
    let articles = || steps.iter().flat_map(|step| &step.articles);
    let jokes = articles().count();
    assert!((3..=16).contains(&jokes), "{jokes}");
    assert!(articles().all(|one| matches!(one.content, ArticleContent::Satire(_))));
}
