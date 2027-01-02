// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn a_player_who_was_neither_best_nor_worst_can_be_news() {
    let mut won = with_players();
    let GameRecords::Moba(games) = &mut won.games;
    games[0].teams.0.players[0].multi_kill = Some(4);
    assert!(is_told(&mut save(&[]), &won, ("QuadraKill", None)));
}

/// A win of our team in one game.
fn with_players() -> DayResult {
    let mut won = result("us", "weak", (1, 0), 600);
    won.games = GameRecords::Moba(vec![game()]);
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
    let used = article.storylines.first().unwrap();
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
        let stars = super::super::stars::of(&mut save, &of).unwrap();
        stars.iter().map(ToString::to_string).collect::<Vec<_>>()
    };
    let all = ["player:ana", "player:bia", "player:caio", "player:davi"];
    assert_eq!(stars(3), all);
    assert_eq!(stars(2), [""; 0]);
}

#[test]
fn a_star_has_a_better_average_than_the_others() {
    let days = ["16", "17", "18", "19", "20"].map(|day| format!("2027-01-{day}"));
    let played = days
        .each_ref()
        .map(|day| (day.as_str(), "team:us", "team:weak", Some((1, 0))));
    let mut save = save(&played);
    for number in 1..=5 {
        let mut of = id("cup", number);
        of.split = key("one");
        let team = |names: &[&str], mark| TeamRecord {
            lead: None,
            players: names.iter().map(|name| line(name, 1, mark)).collect(),
        };
        // The others were better. One of these two played more often, and one less.
        let worse: &[&str] = if number < 3 { &["g"] } else { &["a", "g"] };
        let better: &[&str] = if number == 1 {
            &[]
        } else {
            &["b", "c", "d", "e", "f"]
        };
        let better = team(better, Mark::Awesome);
        let game = GameRecord {
            teams: (team(worse, Mark::Good), better),
            ..game()
        };
        save.games.push((of, GameRecords::Moba(vec![game])));
    }
    let stars = super::super::stars::of(&mut save, &id("cup", 9)).unwrap();
    let names: Vec<_> = stars.iter().map(ToString::to_string).collect();
    let better = ["player:b", "player:c", "player:d", "player:e", "player:f"];
    assert_eq!(names, better);
}
