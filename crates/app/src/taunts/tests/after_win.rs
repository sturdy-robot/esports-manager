// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Someone who won provokes the one they beat. Ana is ours, and Bia plays for the
//! strong team.

use domain::{Count, Mark, Score};
use moba::{GameRecord, PlayerRecord, TeamRecord};

use super::*;

/// Our team beat the strong one today.
const WON: Game<'_> = (TODAY, "team:us", "team:strong", Some((1, 0)));

/// Where the results of today are. After a match of the user's team, the save has
/// them in the evening.
#[derive(Debug, Clone, Copy)]
enum Kept {
    InSave,
    Today,
}

const EVENINGS: [Kept; 2] = [Kept::InSave, Kept::Today];

/// Words for after a win too. Their ids end with `_won`.
fn with_words(mut save: OneTeam) -> OneTeam {
    let won = NewsFact::Taunt(TauntFact::JustWon);
    let run = NewsFact::Taunt(TauntFact::TalkerWon(Count::new(3).unwrap()));
    for (id, mut one) in save.news.excerpts.clone() {
        let mut facts = vec![won];
        if one.rule.place == Place::Record {
            facts.push(run);
            one.gaps = [Gap::STREAK].into();
        }
        if one.rule.place == Place::Opening {
            one.gaps.insert(Gap::SCORE);
        }
        one.rule.subject = Subject::Facts(facts);
        let id = format!("{id}_won").parse().unwrap();
        save.news.excerpts.insert(id, one);
    }
    for (id, mut one) in save.news.quotes.clone() {
        one.rule.when = vec![won];
        let id = format!("{id}_won").parse().unwrap();
        save.news.quotes.insert(id, one);
    }
    save
}

/// A game in which each player had this mark. Ana's team comes first.
fn game(ana: Mark, bia: Mark) -> GameRecord {
    let team = |player: &str, mark| TeamRecord {
        lead: None,
        players: vec![PlayerRecord {
            player: name(player),
            kills: 1,
            deaths: 1,
            assists: 1,
            multi_kill: None,
            mark,
        }],
    };
    GameRecord {
        minutes: 30,
        has_first_won: true,
        teams: (team("ana", ana), team("bia", bia)),
        bad_call: None,
    }
}

/// The evening after the last of these games, which was today.
fn evening(games: &[Game<'_>], (ana, bia): (Mark, Mark), kept: Kept) -> (OneTeam, Vec<DayResult>) {
    let mut save = with_words(save(games));
    let matches = save.matches.get_mut(&key("one")).unwrap();
    let last = matches
        .iter_mut()
        .rev()
        .find(|one| one.game.date == today());
    let last = last.unwrap();
    let id = match_id(last);
    let games = GameRecords::Moba(vec![game(ana, bia)]);
    match kept {
        Kept::InSave => {
            save.games.push((id, games));
            (save, Vec::new())
        }
        Kept::Today => {
            let result = DayResult {
                due: DueMatch {
                    id,
                    game: last.game.clone(),
                },
                score: last.score.take().unwrap(),
                chance: domain::Chance::out_of_1000(500),
                games,
            };
            (save, vec![result])
        }
    }
}

fn after(games: &[Game<'_>], marks: (Mark, Mark), kept: Kept) -> Vec<TauntArticle> {
    let (mut save, results) = evening(games, marks, kept);
    nights(&mut save, &results)
}

// spec: PRES-022
#[test]
fn someone_who_won_provokes_the_one_they_beat() {
    for kept in EVENINGS {
        let all = after(&[WON], (Mark::Good, Mark::Bad), kept);
        // Four evenings of this week could have it.
        assert!((25..50).contains(&all.len()), "{kept:?}: {}", all.len());
        assert_eq!(talkers(&all), set(&["ana"]));
        for article in &all {
            let about = &article.about;
            assert_eq!(about.of_match, id("cup", 1));
            assert_eq!(about.moment, Moment::AfterWin);
            assert_eq!(about.rival.0, name("bia"));
            assert!(!about.is_talker_second);
            let opening = &excerpt(article, "opening_won").unwrap().values;
            let score = Value::Text("1\u{2013}0".to_owned());
            assert_eq!(opening[Gap::SCORE.as_str()], score);
            assert_eq!(excerpt(article, "opening"), None);
            assert_eq!(excerpt(article, "record_won"), None);
        }
    }
}

#[test]
fn the_team_that_the_match_lists_second_can_win_too() {
    let lost = (TODAY, "team:us", "team:strong", Some((0, 1)));
    for kept in EVENINGS {
        let all = after(&[lost], (Mark::Good, Mark::Awesome), kept);
        assert_eq!(talkers(&all), set(&["bia"]));
        assert!(all.iter().all(|one| one.about.is_talker_second));
    }
}

// spec: PRES-022
#[test]
fn only_someone_who_did_better_talks() {
    for marks in [(Mark::Good, Mark::Good), (Mark::Bad, Mark::Good)] {
        for kept in EVENINGS {
            assert_eq!(after(&[WON], marks, kept), []);
        }
    }
    // Someone who wasn't in the match has no mark, and nobody did better than them.
    for side in [0, 1] {
        let (mut save, _) = evening(&[WON], (Mark::Good, Mark::Bad), Kept::InSave);
        let GameRecords::Moba(games) = &mut save.games[0].1;
        let teams = &mut games[0].teams;
        let team = if side == 0 {
            &mut teams.0
        } else {
            &mut teams.1
        };
        team.players.clear();
        assert_eq!(nights(&mut save, &[]), []);
    }
}

// spec: PRES-004
#[test]
fn someone_who_lost_and_had_a_bad_day_does_not_answer() {
    let answers = |bia| {
        let all = after(&[WON], (Mark::Excellent, bia), Kept::InSave);
        assert_ne!(all, []);
        let answers = all.iter().filter_map(|one| excerpt(one, "answers_won"));
        answers.count()
    };
    assert_eq!([Mark::Terrible, Mark::Bad].map(answers), [0, 0]);
    assert!(answers(Mark::Good) > 0);
}

// spec: PRES-010
#[test]
fn the_win_of_today_counts_in_a_run() {
    let games = [
        ("2027-01-10", "team:strong", "team:us", Some((0, 1))),
        ("2027-01-16", "team:us", "team:strong", Some((1, 0))),
        WON,
    ];
    for kept in EVENINGS {
        let all = after(&games, (Mark::Good, Mark::Bad), kept);
        assert_ne!(all, []);
        for article in &all {
            assert!(article.about.is_about_team);
            let record = &excerpt(article, "record_won").unwrap().values;
            assert_eq!(record[Gap::STREAK.as_str()], Value::Number(3));
        }
    }
}

#[test]
fn a_deciding_match_of_today_counts_too() {
    let (mut save, results) = evening(&[WON], (Mark::Good, Mark::Bad), Kept::Today);
    // It only became known today, so the save doesn't have it yet.
    save.matches.get_mut(&key("one")).unwrap().clear();
    assert_eq!(talkers(&nights(&mut save, &results)), set(&["ana"]));
    for change in [
        |id: &mut MatchId| id.split = key("two"),
        |id: &mut MatchId| id.tournament = "tournament:other".parse().unwrap(),
    ] {
        let mut results = results.clone();
        change(&mut results[0].due.id);
        assert_eq!(nights(&mut save, &results), []);
    }
}

/// How many articles have a title about this fact, when our team won like this.
fn titles(fact: TauntFact, best_of: i64, score: (u8, u8)) -> usize {
    let (mut save, _) = evening(&[WON], (Mark::Good, Mark::Bad), Kept::InSave);
    let best_of = domain::BestOf::new(best_of).unwrap();
    let game = &mut save.matches.get_mut(&key("one")).unwrap()[0];
    game.game.best_of = best_of;
    game.score = Score::new(best_of, score.0, score.1);
    let title = save
        .news
        .excerpts
        .get_mut(&"excerpt:title_won".parse().unwrap());
    title.unwrap().rule.subject = Subject::Facts(vec![NewsFact::Taunt(fact)]);
    nights(&mut save, &[]).len()
}

#[test]
fn a_text_can_say_that_the_rival_won_no_game() {
    assert!(titles(TauntFact::JustSwept, 3, (2, 0)) > 0);
    assert_eq!(titles(TauntFact::JustSwept, 3, (2, 1)), 0);
    // A single game is nothing special.
    assert_eq!(titles(TauntFact::JustSwept, 1, (1, 0)), 0);
}

#[test]
fn a_text_can_say_that_it_was_the_final() {
    assert_eq!(titles(TauntFact::JustWonTitle, 1, (1, 0)), 0);
    let mut save = played_cup::save(knockout(TEAMS), &[WON]);
    let only = &mut save.matches.get_mut(&key("one")).unwrap()[0];
    (only.stage, only.number) = (key("final"), 2);
    let games = GameRecords::Moba(vec![game(Mark::Good, Mark::Bad)]);
    save.games = vec![(match_id(only), games)];
    save.content = super::save(&[]).content;
    save.news = choices();
    let mut save = with_words(save);
    let title = save
        .news
        .excerpts
        .get_mut(&"excerpt:title_won".parse().unwrap());
    let won = NewsFact::Taunt(TauntFact::JustWonTitle);
    title.unwrap().rule.subject = Subject::Facts(vec![won]);
    assert_eq!(talkers(&nights(&mut save, &[])), set(&["ana"]));
}

// spec: PRES-009
#[test]
fn an_evening_has_one_provocation_of_either_kind() {
    let games = [
        ("2027-01-25", "team:weak", "team:us", None),
        ("2027-01-25", "team:strong", "team:us", None),
        WON,
    ];
    for kept in EVENINGS {
        let all = after(&games, (Mark::Good, Mark::Bad), kept);
        let of = |moment| {
            let own = all.iter().filter(move |one| one.about.moment == moment);
            own.cloned().collect::<Vec<_>>()
        };
        assert_eq!(talkers(&of(Moment::AfterWin)), set(&["ana"]));
        // Nobody looks ahead to a team that they met today.
        assert_eq!(talkers(&of(Moment::BeforeMatch)), set(&["ana", "caio"]));
    }
}

// spec: PRES-009
#[test]
fn someone_who_was_provoked_and_won_already_has_the_last_word() {
    let (mut save, _) = evening(&[WON], (Mark::Good, Mark::Bad), Kept::InSave);
    let mut kept = rest::earlier(2, "bia", "ana");
    kept.about.of_match = id("cup", 1);
    save.taunts = vec![kept];
    // The article about the match tells it.
    assert_eq!(nights(&mut save, &[]), []);
    save.taunts[0].about.of_match = id("cup", 2);
    assert_eq!(talkers(&nights(&mut save, &[])), set(&["ana"]));
}

#[test]
fn nobody_talks_after_a_win_without_words_for_it() {
    let (mut save, _) = evening(&[WON], (Mark::Good, Mark::Bad), Kept::InSave);
    save.news = choices();
    assert_eq!(nights(&mut save, &[]), []);
}
