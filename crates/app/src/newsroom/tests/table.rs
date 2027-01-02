// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

const WON: [Game<'_>; 3] = [
    ("2027-01-16", "team:weak", "team:us", Some((0, 1))),
    ("2027-01-17", "team:us", "team:strong", Some((1, 0))),
    ("2027-01-18", "team:weak", "team:strong", Some((0, 1))),
];

/// The storyline that led, its team and its run, and what the title calls a streak.
fn led(games: &[Game<'_>], result: DayResult) -> Option<(String, String, Option<Value>)> {
    let articles = written(&mut save(games), &[result]);
    let article = of_match(&articles[0]);
    let used = article.storylines.first()?;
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

#[test]
fn a_text_waits_until_its_gaps_are_known() {
    let won = result("us", "weak", (1, 0), 600);
    let with = |gap| {
        let mut save = save(&[]);
        save.news.storylines.clear();
        let close = Subject::Facts(vec![fact("WinnerWonLast")]);
        let before = [("2027-01-16", "team:us", "team:weak", Some((1, 0))); 3];
        save.results = self::save(&before).results;
        add(&mut save.news, "special", rule(Place::Title, close), &[gap]);
        told_title(&mut save, &won)
    };
    assert_eq!(with(Gap::WINNER), "special");
    assert_eq!(with(Gap::PLAYER), "any");
}

#[test]
fn a_win_after_losing_the_last_one_is_a_revenge() {
    let won = result("us", "weak", (1, 0), 600);
    let after = |last| {
        let before = [("2027-01-16", "team:us", "team:weak", Some(last))];
        is_told(&mut save(&before), &won, ("LoserWonLast", None))
    };
    assert!(after((0, 1)));
    assert!(!after((1, 0)));
}

#[test]
fn the_loser_led_when_it_was_ahead_in_games() {
    let led = |winners: [bool; 3]| {
        let games = winners.map(|has_first_won| GameRecord {
            has_first_won,
            ..game()
        });
        let mut won = result("us", "weak", (2, 1), 600);
        won.games = GameRecords::Moba(games.into());
        is_told(&mut save(&[]), &won, ("LoserLed", Some(1)))
    };
    assert!(led([false, true, true]));
    assert!(!led([true, false, true]));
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

/// The title about a fact, and what it calls a streak.
fn streak_of(save: &mut OneTeam, result: &DayResult, (name, number): (&str, i64)) -> Option<Value> {
    let fact = NewsFact::named(name, Some(number)).unwrap();
    save.news.storylines.clear();
    let title = rule(Place::Title, Subject::Facts(vec![fact]));
    add(&mut save.news, "special", title, &[Gap::STREAK]);
    let articles = written(save, from_ref(result));
    let title = &of_match(&articles[0]).excerpts[0];
    title.values.get("streak").cloned()
}

// spec: STRY-010
#[test]
fn finals_lost_to_the_same_team_are_counted() {
    let of = |number, last: &str, least| {
        let finals = [
            ("2027-01-10", "team:us", "team:strong", Some((1, 0))),
            ("2027-01-12", "team:strong", "team:us", Some((0, 1))),
        ];
        let mut save = played_cup::save(knockout(TEAMS), &finals);
        for one in save.matches.get_mut(&key("one")).unwrap() {
            (one.stage, one.number) = (key("final"), 2);
        }
        save.news = choices();
        let mut played = result(last, "strong", (1, 0), 600);
        (played.due.id.stage, played.due.id.number) = (key("final"), number);
        streak_of(&mut save, &played, ("LostFinalsToWinner", least))
    };
    assert_eq!(of(2, "us", 3), Some(Value::Number(3)));
    assert_eq!(of(2, "us", 4), None);
    // Another match between the two, and a final against another team.
    assert_eq!(of(1, "us", 1), None);
    assert_eq!(of(2, "weak", 2), None);
}

// spec: PRES-011
#[test]
fn a_run_against_one_team_ends() {
    let lost = ("2027-01-10", "team:us", "team:strong", Some((0, 1)));
    let between = ("2027-01-11", "team:weak", "team:strong", Some((1, 0)));
    let games = [lost, lost, between, lost];
    let won = result("us", "strong", (1, 0), 600);
    let of = |games: &[Game<'_>], least| {
        streak_of(&mut save(games), &won, ("LoserHadWonAgainst", least))
    };
    assert_eq!(of(&games, 3), Some(Value::Number(3)));
    assert_eq!(of(&games, 4), None);
    assert_eq!(of(&games[1..], 3), None);
}

#[test]
fn a_bracket_sends_teams_on_and_out() {
    let on = |number, fact| {
        let mut save = played_cup::save(play_in(TEAMS), &[]);
        save.news = choices();
        let mut played = result("us", "strong", (1, 0), 600);
        played.due.id.stage = key("final");
        played.due.id.number = number;
        is_told(&mut save, &played, (fact, None))
    };
    assert!(on(2, "WinnerIn") && !on(1, "WinnerIn"));
    assert!(on(1, "LoserOut") && !on(2, "LoserOut"));
    assert!(!on(2, "Final"));
}

// spec: STRY-009
#[test]
fn a_bracket_tells_what_a_result_leads_to() {
    let in_cup = |cup, number, new: &[DueMatch], name: &str| {
        let mut save = played_cup::save(cup, &[]);
        save.news = choices();
        let fact = NewsFact::named(name, None).unwrap();
        save.news.storylines.clear();
        let title = rule(Place::Title, Subject::Facts(vec![fact]));
        add(&mut save.news, "special", title, &[]);
        let mut played = result("us", "strong", (1, 0), 600);
        played.due.id.stage = key("final");
        played.due.id.number = number;
        let articles = about_matches(&mut save, today(), &[played], new).unwrap();
        names(&articles[0])[0] == "special"
    };
    let on = |number, new: &[DueMatch], name: &str| in_cup(second_chance(TEAMS), number, new, name);
    let next = |number, teams: (&str, &str)| {
        let mut due = result(teams.0, teams.1, (1, 0), 500).due;
        due.id.stage = key("final");
        due.id.number = number;
        due
    };
    let of_loser = next(2, ("strong", "weak"));
    // The winner waits for the one that wins the second match.
    let first = |name| on(1, from_ref(&of_loser), name);
    assert!(first("WinnerPlaysOn") && first("WinnerWaits") && first("LoserLastChance"));
    assert!(!first("WinnerIn") && !first("LoserOut") && !first("Final"));
    // After the second one, both teams of the third are known.
    let second = |name| on(2, &[next(3, ("weak", "us"))], name);
    assert!(second("WinnerPlaysOn") && second("LoserOut"));
    assert!(!second("WinnerWaits") && !second("LoserLastChance"));
    let third = |name| on(3, &[], name);
    assert!(third("Final") && third("LoserOut"));
    assert!(!third("WinnerPlaysOn") && !third("WinnerWaits") && !third("LoserLastChance"));
    // Someone who can lose twice has no last chance after the first defeat.
    let twice = |number| in_cup(third_chance(TEAMS), number, &[], "LoserLastChance");
    assert!(!twice(1) && twice(2));
}

#[test]
fn a_match_that_became_known_today_can_be_the_next_one() {
    let won = result("us", "weak", (1, 0), 600);
    let mut save = save(&[("2027-03-13", "team:us", "team:strong", None)]);
    let after = |day: &str, split| {
        let mut due = result("weak", "strong", (1, 0), 500).due;
        due.game.date = day.parse().unwrap();
        due.id.split = key(split);
        due.id.number = 30;
        due
    };
    let mut next_of_loser = |new: &[DueMatch]| {
        let text = rule(Place::Next, Subject::Any);
        add(&mut save.news, "next", text, &[Gap::NEXT[1]]);
        let articles = about_matches(&mut save, today(), from_ref(&won), new).unwrap();
        save.news.excerpts.remove(&"excerpt:next".parse().unwrap());
        let used = of_match(&articles[0]).excerpts.last().unwrap();
        used.values.get("loser_next").cloned()
    };
    let strong = Value::Team("team:strong".parse().unwrap());
    assert_eq!(next_of_loser(&[after("2027-02-06", "one")]), Some(strong));
    assert_eq!(next_of_loser(&[]), None);
    // The next split isn't what comes next.
    assert_eq!(next_of_loser(&[after("2027-02-06", "two")]), None);
}
