// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};
use std::slice::from_ref;

use domain::{
    Available, BestOf, Chance, Date, Effect, Gap, Mark, Match, NewsKind, Place, RegionSide, Rule,
    Scene, Score, Size, Storyline, StorylineId, Subject, days_later,
};
use moba::{GameRecord, PlayerRecord, TeamRecord};

use super::{
    AboutMatch, Article, ArticleContent, MatchArticle, NewsChoices, Value, about_matches, at_night,
};
use crate::results::{DayResult, GameRecords};
use crate::save::fake::OneTeam;
use crate::test_world::career::{career, id};
use crate::test_world::played_cup::{self, Game, TEAMS};
use crate::test_world::{key, knockout, league, player};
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
    about_matches(save, today(), results).unwrap()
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

const WON: [Game<'_>; 3] = [
    ("2027-01-16", "team:weak", "team:us", Some((0, 1))),
    ("2027-01-17", "team:us", "team:strong", Some((1, 0))),
    ("2027-01-18", "team:weak", "team:strong", Some((0, 1))),
];

/// The storyline that led, its team and its run, and what the title calls a streak.
fn led(games: &[Game<'_>], result: DayResult) -> Option<(String, String, Option<Value>)> {
    let articles = written(&mut save(games), &[result]);
    let article = of_match(&articles[0]);
    let used = article.storyline.as_ref()?;
    let streak = article.excerpts[0].values.get("streak").cloned();
    assert_eq!(
        used.run.map(Value::Number),
        streak,
        "a streak is as long as its run"
    );
    Some((used.id.to_string(), used.team.to_string(), streak))
}

#[test]
fn a_streak_counts_todays_match() {
    let of = |storyline: &str, team: &str, streak| {
        Some((storyline.to_owned(), team.to_owned(), Some(streak)))
    };
    let third = result("us", "strong", (1, 0), 600);
    let winning = of("storyline:winning", "team:us", Value::Number(3));
    assert_eq!(led(&WON, third.clone()), winning);
    assert_eq!(led(&WON[1..], third), None);

    // Our team lost in between, so weak has the only streak.
    let broken = [
        WON[0],
        ("2027-01-17", "team:us", "team:weak", Some((1, 0))),
        ("2027-01-18", "team:strong", "team:us", Some((1, 0))),
    ];
    let ended = result("us", "weak", (1, 0), 600);
    let losing = of("storyline:losing", "team:weak", Value::Number(3));
    assert_eq!(led(&broken, ended), losing);
}

// spec: STRY-002
#[test]
fn a_run_is_news_again_only_when_it_is_much_longer() {
    let mut save = save(&WON);
    let won = result("us", "strong", (1, 0), 600);
    let winning: StorylineId = "storyline:winning".parse().unwrap();
    let mut title = |run, team: &str| {
        let told = domain::Told { article: 1, run };
        save.news.told = [((winning.clone(), team.parse().unwrap()), told)].into();
        told_title(&mut save, &won)
    };
    // Another one leads.
    assert_eq!(title(Some(2), "team:us"), "leader");
    assert_eq!(title(Some(0), "team:us"), "winning");
    // The news told it about someone else.
    assert_eq!(title(Some(2), "team:weak"), "winning");
}

fn told_title(save: &mut OneTeam, result: &DayResult) -> String {
    told(save, from_ref(result)).remove(0)
}

#[test]
fn a_leader_has_played_three_matches() {
    let before = [
        ("2027-01-16", "team:us", "team:weak", Some((1, 0))),
        ("2027-01-17", "team:us", "team:strong", Some((0, 1))),
        ("2027-01-18", "team:strong", "team:weak", Some((0, 1))),
    ];
    let won = result("us", "weak", (1, 0), 600);
    assert_eq!(told(&mut save(&before), from_ref(&won)), ["leader"]);
    assert_eq!(told(&mut save(&before[1..]), from_ref(&won)), ["any"]);

    // Today's other match counts too. With it, strong has the same record, and
    // it won against us.
    let mut passed = [won.clone(), result("strong", "weak", (1, 0), 600)];
    passed[1].due.id.number = 10;
    assert_eq!(told(&mut save(&before), &passed)[1], "any");

    let mut elsewhere = save(&before);
    elsewhere.tournaments.clear();
    assert_eq!(told(&mut elsewhere, from_ref(&won)), ["any"]);
    let mut of_another_stage = won;
    of_another_stage.due.id.stage = key("final");
    let told = told(&mut save(&before), &[of_another_stage]);
    assert_eq!(told, ["any"]);
}

/// What the gaps of a paragraph with everything about the table stand for.
fn table_values(save: &mut OneTeam, result: &DayResult) -> BTreeMap<String, Value> {
    let gaps = Gap::OF_MATCH;
    for excerpt in save.news.excerpts.values_mut() {
        excerpt.gaps = BTreeSet::new();
    }
    for gap in gaps {
        // One for each gap, so a missing one doesn't hide the others.
        let only = rule(Place::Detail, Subject::Any);
        add(
            &mut save.news,
            &format!("about_{}", gap.as_str()),
            only,
            &[gap],
        );
    }
    let mut values = BTreeMap::new();
    // An article has up to three details, and the others come next time.
    for _ in 0..10 {
        for article in written(save, from_ref(result)) {
            for used in &of_match(&article).excerpts {
                values.extend(used.values.clone());
            }
            save.news.note(&article);
        }
    }
    values
}

#[test]
fn a_text_can_name_places_records_and_the_next_match() {
    let games = [
        ("2027-01-16", "team:us", "team:weak", Some((1, 0))),
        ("2027-01-17", "team:strong", "team:us", Some((1, 0))),
        ("2027-01-30", "team:weak", "team:strong", None),
        ("2027-02-06", "team:strong", "team:us", None),
        ("2027-02-13", "team:us", "team:weak", None),
    ];
    let won = result("us", "weak", (1, 0), 600);
    let values = table_values(&mut save(&games), &won);
    let team = |name: &str| Value::Team(name.parse().unwrap());
    let text = |text: &str| Value::Text(text.to_owned());
    let expected = [
        ("loser_next", team("team:strong")),
        ("loser_place", Value::Place(3)),
        ("loser_record", text("0\u{2013}2")),
        ("winner_next", team("team:strong")),
        ("winner_place", Value::Place(1)),
        ("winner_record", text("2\u{2013}1")),
    ];
    let expected = expected.map(|(gap, value)| (gap.to_owned(), value));
    assert_eq!(values, BTreeMap::from(expected));

    // After the last match, nobody has a next one.
    let last = table_values(&mut save(&games[..2]), &won);
    assert!(!last.contains_key("winner_next") && !last.contains_key("loser_next"));
}

#[test]
fn a_final_decides_the_title() {
    let on = |number, stage: &str| {
        let mut save = played_cup::save(knockout(TEAMS), &[]);
        save.news = choices();
        let mut played = result("us", "strong", (1, 0), 600);
        played.due.id.stage = key(stage);
        played.due.id.number = number;
        told_title(&mut save, &played)
    };
    assert_eq!(on(2, "final"), "title");
    assert_eq!(on(1, "final"), "any");
    assert_eq!(on(2, "all"), "any");
    assert_eq!(on(9, "final"), "any");
}

/// A save with a harsh title, which the news used before the others.
fn with_harsh_title() -> OneTeam {
    let mut save = save(&[]);
    let harsh = Rule {
        is_harsh: true,
        ..rule(Place::Title, Subject::Any)
    };
    add(&mut save.news, "harsh", harsh, &[]);
    save
}

// spec: NEWS-014
#[test]
fn only_harsher_news_is_harsh_on_the_users_team() {
    let with_harsh = |effects: &[Effect], result: DayResult| {
        let mut save = with_harsh_title();
        save.effects = effects.iter().copied().collect();
        // Only a user who gets it on purpose sees it before the others.
        let harsh = &"excerpt:harsh".parse().unwrap();
        save.news.excerpts.get_mut(harsh).unwrap().last_used = Some(1);
        told_title(&mut save, &result)
    };
    let lost = || result("strong", "us", (1, 0), 600);
    let won = || result("us", "strong", (1, 0), 600);
    let background = [Effect::HarsherNews];
    assert_eq!(with_harsh(&background, lost()), "harsh");
    assert_eq!(with_harsh(&[], lost()), "any");
    assert_eq!(with_harsh(&background, won()), "any");
    let mut next_season = lost();
    next_season.due.id.season = 2;
    assert_eq!(with_harsh(&background, next_season), "any");
}

#[test]
fn nobody_is_harsh_by_accident() {
    let mut save = with_harsh_title();
    save.news
        .excerpts
        .retain(|id, one| id.to_string() == "excerpt:harsh" || one.rule.place != Place::Title);
    let ours = result("strong", "us", (1, 0), 600);
    let other = result("strong", "weak", (1, 0), 600);
    let articles = written(&mut save, &[ours, other]);
    assert_eq!(articles.len(), 1);
    assert_eq!(of_match(&articles[0]).about.loser.to_string(), "team:weak");
}

// spec: NEWS-023
#[test]
fn a_favourite_that_loses_abroad_can_get_harsh_news() {
    let titles = |region: &str, chance| {
        let titles = (0..20).map(|days| {
            let mut save = with_harsh_title();
            let strong = &"team:strong".parse().unwrap();
            save.rivals.get_mut(strong).unwrap().region = region.parse().unwrap();
            let lost = result("strong", "us", (1, 0), chance);
            let day = days_later(today(), days);
            let articles = about_matches(&mut save, day, &[lost]).unwrap();
            names(&articles[0]).remove(0)
        });
        titles.collect::<BTreeSet<_>>()
    };
    assert!(titles("region:korea", 400).contains("harsh"));
    assert!(!titles("region:korea", 500).contains("harsh"));
    assert!(!titles("region:brazil", 400).contains("harsh"));
}

#[test]
fn a_portal_takes_the_side_of_its_region() {
    let titles = |of_portal: Option<&str>, winner: &str, loser: &str| {
        let mut save = save(&[]);
        let strong = &"team:strong".parse().unwrap();
        save.rivals.get_mut(strong).unwrap().region = "region:korea".parse().unwrap();
        for (name, side) in [("pride", RegionSide::Won), ("grief", RegionSide::Lost)] {
            let one = Rule {
                side: Some(side),
                ..rule(Place::Title, Subject::Any)
            };
            add(&mut save.news, name, one, &[]);
        }
        // Only these two, so a portal without a side has nothing to say.
        let any = "excerpt:any".parse().unwrap();
        save.news.excerpts.remove(&any);
        let site = "portal:site".parse().unwrap();
        let region = of_portal.map(|region| region.parse().unwrap());
        save.news.portals.insert(site, region);
        told(&mut save, &[result(winner, loser, (1, 0), 600)])
    };
    let brazil = Some("region:brazil");
    assert_eq!(titles(brazil, "us", "strong"), ["pride"]);
    assert_eq!(titles(brazil, "strong", "us"), ["grief"]);
    let nothing: [&str; 0] = [];
    assert_eq!(titles(brazil, "us", "weak"), nothing);
    assert_eq!(titles(None, "us", "strong"), nothing);
    // The user works in Brazil, so they don't read this one.
    assert_eq!(titles(Some("region:korea"), "strong", "us"), nothing);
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

/// A win of our team, with two players in each.
fn with_players() -> DayResult {
    let team = |players| TeamRecord {
        lead: None,
        players,
    };
    let game = GameRecord {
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
    };
    let mut won = result("us", "weak", (1, 0), 600);
    won.games = GameRecords::Moba(vec![game]);
    won
}

#[test]
fn a_paragraph_about_a_player_has_their_numbers() {
    let about = |name: &str| {
        let mut save = save(&[]);
        let of_player = [
            Gap::PLAYER,
            Gap::PLAYER_TEAM,
            Gap::plain("kda"),
            Gap::plain("kills"),
        ];
        let subject = Subject::Facts(vec![fact(name)]);
        add(
            &mut save.news,
            "player",
            rule(Place::Detail, subject),
            &of_player,
        );
        let articles = written(&mut save, &[with_players()]);
        let article = of_match(&articles[0]);
        article.excerpts.get(3).map(|one| one.values.clone())
    };
    let of = |player: &str, team: &str, kda: &str, kills| {
        let values = [
            ("kda", Value::Text(kda.to_owned())),
            ("kills", Value::Number(kills)),
            ("player", Value::Player(player.parse().unwrap())),
            ("player_team", Value::Team(team.parse().unwrap())),
        ];
        Some(values.map(|(gap, value)| (gap.to_owned(), value)).into())
    };
    assert_eq!(about("Best"), of("player:bia", "team:us", "9/2/5", 9));
    assert_eq!(about("Pentakill"), of("player:bia", "team:us", "9/2/5", 9));
    assert_eq!(about("Worst"), of("player:caio", "team:weak", "1/2/5", 1));
    assert_eq!(about("IsStar"), None);
}

#[test]
fn a_paragraph_can_name_the_role() {
    let role = |role: &str| {
        let mut save = save(&[]);
        let mut bia = player("Bia", "2006-03-14", "team:us", 75);
        bia.role = role.parse().unwrap();
        save.content.players = [("player:bia".parse().unwrap(), bia)].into();
        let named = save.content.roles.values().next().unwrap().clone();
        save.content
            .roles
            .insert("role:coach".parse().unwrap(), named);
        let subject = Subject::Facts(vec![fact("Best")]);
        add(
            &mut save.news,
            "player",
            rule(Place::Detail, subject),
            &[Gap::ROLE],
        );
        let articles = written(&mut save, &[with_players()]);
        let mut values = of_match(&articles[0]).excerpts[3].values.clone();
        // The role follows how people refer to the player.
        assert!(values.contains_key("player"));
        values.remove("role").unwrap()
    };
    assert_eq!(role("role:bot"), Value::Role("role:bot".parse().unwrap()));
    assert!(matches!(role("role:coach"), Value::Text(_)));
}

#[test]
fn a_storyline_about_a_player_is_about_their_team() {
    let mut save = save(&[]);
    let id: StorylineId = "storyline:bad_day".parse().unwrap();
    let bad_day = Storyline::new(Size::Huge, vec![fact("Worst")], BTreeSet::new());
    save.news.storylines.insert(id.clone(), bad_day.unwrap());
    let title = rule(Place::Title, Subject::Storyline(id));
    add(&mut save.news, "bad_day", title, &[Gap::PLAYER]);
    let articles = written(&mut save, &[with_players()]);
    let article = of_match(&articles[0]);
    assert_eq!(names(&articles[0])[0], "bad_day");
    let used = article.storyline.as_ref().unwrap();
    assert_eq!(
        (used.team.to_string(), used.run),
        ("team:weak".into(), None)
    );
}

/// Our team beat weak three times, and Bia was always much better than the others.
#[test]
fn a_star_has_the_best_marks_of_the_season() {
    let games = [
        ("2027-01-16", "team:us", "team:weak", Some((1, 0))),
        ("2027-01-17", "team:us", "team:weak", Some((1, 0))),
        ("2027-01-18", "team:us", "team:weak", Some((1, 0))),
        ("2027-01-30", "team:us", "team:weak", None),
    ];
    let stars = |played: usize| {
        let mut save = save(&games[..]);
        for number in 1..=u16::try_from(played).unwrap() {
            let mut of = id("cup", number);
            of.split = key("one");
            save.games.push((of, with_players().games));
        }
        let of = id("cup", 9);
        let stars = super::stars::of(&mut save, &of).unwrap();
        stars.iter().map(ToString::to_string).collect::<Vec<_>>()
    };
    let all = ["player:ana", "player:bia", "player:caio", "player:davi"];
    assert_eq!(stars(3), all);
    assert_eq!(stars(2), [""; 0]);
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
fn a_world_without_words_has_no_news() {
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
