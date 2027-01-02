// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// The strong team won the last three matches against ours.
pub(super) const RUN: [Game<'_>; 4] = [
    ("2027-01-10", "team:us", "team:strong", Some((0, 1))),
    ("2027-01-12", "team:strong", "team:us", Some((1, 0))),
    ("2027-01-16", "team:us", "team:strong", Some((0, 1))),
    NEXT,
];

// spec: PRES-010
#[test]
fn someone_who_always_wins_talks_about_the_whole_team() {
    let mut save = save(&RUN);
    let all = nights(&mut save, &[]);
    let of = |player: &str| {
        let player = name(player);
        all.iter().filter(move |one| one.about.talker.0 == player)
    };
    assert!(of("bia").count() > of("ana").count());
    for article in of("bia") {
        assert!(article.about.is_about_team);
        assert_eq!(article.about.reaction, Reaction::Motivated);
    }
    let about_team = of("ana").filter(|one| one.about.is_about_team).count();
    assert!((1..of("ana").count()).contains(&about_team));
}

// spec: PRES-010
#[test]
fn a_text_can_name_the_record() {
    let mut save = save(&RUN);
    let count = NewsFact::named("TalkerWon", Some(3)).unwrap();
    let title = save
        .news
        .excerpts
        .get_mut(&"excerpt:title".parse().unwrap());
    let title = title.unwrap();
    title.rule.subject = Subject::Facts(vec![count]);
    title.gaps = [Gap::STREAK].into();
    let all = nights(&mut save, &[]);
    // Our team lost them all, so only the other player has a title here.
    assert_eq!(talkers(&all), set(&["bia"]));
    for article in &all {
        let value = |name, gap: Gap| excerpt(article, name).unwrap().values[gap.as_str()].clone();
        assert_eq!(value("title", Gap::STREAK), Value::Number(3));
    }
}

// spec: PRES-010
#[test]
fn a_text_can_name_the_last_score() {
    let mut save = save(&[RUN[2], NEXT]);
    let score = |save: &mut OneTeam, fact| {
        let summary = "excerpt:summary".parse().unwrap();
        let summary = save.news.excerpts.get_mut(&summary).unwrap();
        summary.rule.subject = Subject::Facts(vec![NewsFact::Taunt(fact)]);
        summary.gaps = [Gap::LAST_SCORE].into();
        let all = nights(save, &[]);
        for article in &all {
            let values = &excerpt(article, "summary").unwrap().values;
            let score = Value::Text("1\u{2013}0".to_owned());
            assert_eq!(values[Gap::LAST_SCORE.as_str()], score);
        }
        talkers(&all)
    };
    // The winner comes first, whoever talks.
    assert_eq!(score(&mut save, TauntFact::TalkerWonLast), set(&["bia"]));
    assert_eq!(score(&mut save, TauntFact::TalkerLostLast), set(&["ana"]));
}

// spec: PRES-010
#[test]
fn two_finals_in_a_row_are_a_record() {
    let mut save = played_cup::save(knockout(TEAMS), &RUN);
    let matches = save.matches.get_mut(&key("one")).unwrap();
    // The second match of the bracket is the final, in two seasons.
    for one in &mut *matches {
        one.stage = key("final");
        one.number = if one.score.is_some() { 2 } else { 1 };
    }
    matches.remove(0);
    save.content = super::save(&[]).content;
    let mut save = with_due(save);
    save.news = choices();
    let won = NewsFact::named("TalkerWonFinals", Some(2)).unwrap();
    let title = save
        .news
        .excerpts
        .get_mut(&"excerpt:title".parse().unwrap());
    title.unwrap().rule.subject = Subject::Facts(vec![won]);
    assert_eq!(talkers(&nights(&mut save, &[])), set(&["bia"]));
    let next = NewsFact::Taunt(TauntFact::BeforeFinal);
    let title = save
        .news
        .excerpts
        .get_mut(&"excerpt:title".parse().unwrap());
    title.unwrap().rule.subject = Subject::Facts(vec![next]);
    assert_eq!(nights(&mut save, &[]), []);
    save.due[0].id.number = 2;
    assert_ne!(nights(&mut save, &[]), []);
}
