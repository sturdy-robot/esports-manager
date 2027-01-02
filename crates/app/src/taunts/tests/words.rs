// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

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
fn a_role_is_the_players_own() {
    let mut save = save(&[NEXT]);
    // The first one of the squad plays something else.
    let mut other = player("Abel", "2006-03-14", "team:us", 60);
    other.role = "role:top".parse().unwrap();
    save.content.players.insert(name("abel"), other);
    let all = nights(&mut save, &[]);
    assert_ne!(all, []);
    for article in &all {
        let values = &excerpt(article, "talks").unwrap().values;
        let mid = Value::Role("role:mid".parse().unwrap());
        assert_eq!(values[Gap::SPEAKER_ROLE.as_str()], mid);
    }
}

#[test]
fn a_text_waits_for_what_it_names() {
    let mut save = save(&[NEXT]);
    let title = "excerpt:title".parse().unwrap();
    save.news.excerpts.get_mut(&title).unwrap().gaps = [Gap::LAST_SCORE].into();
    // The two teams never met.
    assert_eq!(nights(&mut save, &[]), []);
}

#[test]
fn a_title_is_about_what_matters_most() {
    let mut save = save(&record::RUN);
    let run = NewsFact::named("TalkerWon", Some(3)).unwrap();
    let plain = save.news.excerpts[&"excerpt:title".parse().unwrap()].clone();
    for (id, fact) in [("run", run), ("any", NewsFact::Taunt(TauntFact::AboutTeam))] {
        let mut one = plain.clone();
        one.rule.subject = Subject::Facts(vec![fact]);
        let id = format!("excerpt:{id}").parse().unwrap();
        save.news.excerpts.insert(id, one);
    }
    let all = nights(&mut save, &[]);
    let of_winner = all.iter().filter(|one| one.about.talker.0 == name("bia"));
    assert!(of_winner.clone().count() > 0);
    assert!(of_winner.clone().all(|one| excerpt(one, "run").is_some()));
}

#[test]
fn words_about_a_whole_team_are_only_for_that() {
    let mut save = save(&[NEXT]);
    let mut one = save.news.excerpts[&"excerpt:title".parse().unwrap()].clone();
    one.rule.subject = Subject::Facts(vec![NewsFact::Taunt(TauntFact::AboutTeam)]);
    save.news
        .excerpts
        .insert("excerpt:whole".parse().unwrap(), one);
    let mut seen = BTreeSet::new();
    for one in nights(&mut save, &[]) {
        let is_about_team = one.about.is_about_team;
        assert_eq!(excerpt(&one, "whole").is_some(), is_about_team);
        seen.insert(is_about_team);
    }
    assert_eq!(seen.len(), 2);
}

#[test]
fn someone_talks_the_way_they_are() {
    let mut save = save(&[NEXT]);
    save.personalities = [
        (name("ana"), personality([50, 50, 50, 50, 90, 50])),
        (name("bia"), personality([50, 50, 90, 50, 50, 50])),
    ]
    .into();
    let quotes = &mut save.news.quotes;
    let plain = quotes.clone();
    quotes.clear();
    for (id, one) in plain {
        for nature in [Description::Proud, Description::HotHeaded] {
            let mut one = one.clone();
            one.rule.nature = Some(nature);
            let id = format!("{id}_{nature:?}").to_lowercase().parse().unwrap();
            quotes.insert(id, one);
        }
    }
    let said = |article: &TauntArticle, place| {
        let said = excerpt(article, place)?.said.as_ref()?;
        Some(said.id.to_string())
    };
    let all = nights(&mut save, &[]);
    let mut answers = BTreeSet::new();
    for article in &all {
        let (own, other) = if article.about.talker.0 == name("ana") {
            ("proud", "hotheaded")
        } else {
            ("hotheaded", "proud")
        };
        assert_eq!(said(article, "talks"), Some(format!("quote:taunt_{own}")));
        if let Some(answer) = said(article, "answers") {
            assert_eq!(answer, format!("quote:answer_{other}"));
            answers.insert(answer);
        }
    }
    assert_eq!(answers.len(), 2);
}
