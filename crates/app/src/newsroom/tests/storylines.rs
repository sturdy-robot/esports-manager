// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

const THREE_WINS: [Game<'_>; 3] = [
    ("2027-01-16", "team:us", "team:weak", Some((1, 0))),
    ("2027-01-17", "team:us", "team:strong", Some((1, 0))),
    ("2027-01-18", "team:us", "team:weak", Some((1, 0))),
];

/// Adds a storyline with a title, and returns its id.
fn tell(save: &mut OneTeam, name: &str, size: Size, facts: &[NewsFact]) -> StorylineId {
    let id: StorylineId = format!("storyline:{name}").parse().unwrap();
    let storyline = Storyline::new(size, facts.to_vec(), BTreeSet::new());
    let all = &mut save.news.storylines;
    all.insert(id.clone(), storyline.unwrap());
    let title = rule(Place::Title, Subject::Storyline(id.clone()));
    add(&mut save.news, name, title, &[]);
    id
}

#[test]
fn a_deciding_game_comes_after_the_days_other_matches() {
    let lost = result("weak", "us", (1, 0), 400);
    let mut decider = result("us", "weak", (1, 0), 600);
    decider.due.id.number = 10;
    let day = [lost, decider];
    let is_true = |name: &str, number| {
        let fact = NewsFact::named(name, number).unwrap();
        let mut save = save(&THREE_WINS);
        save.news.storylines.clear();
        tell(&mut save, "special", Size::Huge, &[fact]);
        told(&mut save, &day).pop().unwrap() == "special"
    };
    assert!(!is_true("WinnerWon", Some(2)), "the run ended today");
    assert!(is_true("LoserWonLast", None));
    assert!(!is_true("WinnerWonLast", Some(1)));
}

#[test]
fn the_place_before_a_deciding_game_has_todays_results() {
    // Strong leads because it beat us. Then it loses to weak today.
    let games = [
        ("2027-01-16", "team:strong", "team:us", Some((1, 0))),
        ("2027-01-16", "team:us", "team:weak", Some((1, 0))),
        ("2027-01-17", "team:strong", "team:weak", Some((1, 0))),
        ("2027-01-17", "team:us", "team:weak", Some((1, 0))),
        ("2027-01-18", "team:weak", "team:strong", Some((1, 0))),
        ("2027-01-23", "team:weak", "team:strong", None),
    ];
    let mut regular = result("weak", "strong", (1, 0), 500);
    regular.due.id.number = 6;
    let mut first = save(&games);
    first.news.storylines.clear();
    let fact = NewsFact::named("WinnerInTop", Some(1)).unwrap();
    tell(&mut first, "special", Size::Huge, &[fact]);
    let decider = result("us", "strong", (1, 0), 500);
    assert_eq!(
        told(&mut first, &[regular, decider]).pop().unwrap(),
        "special"
    );
}

#[test]
fn a_place_before_today_ignores_the_days_other_matches() {
    // We lead because we beat strong. Strong then wins another match today.
    let games = [
        ("2027-01-16", "team:us", "team:strong", Some((1, 0))),
        ("2027-01-16", "team:us", "team:weak", Some((1, 0))),
        ("2027-01-17", "team:strong", "team:weak", Some((1, 0))),
        ("2027-01-17", "team:strong", "team:weak", Some((1, 0))),
        ("2027-01-18", "team:weak", "team:us", Some((1, 0))),
        ("2027-01-23", "team:strong", "team:weak", None),
        ("2027-01-23", "team:us", "team:strong", None),
    ];
    let mut save = save(&games);
    save.news.storylines.clear();
    let fact = NewsFact::named("WinnerInTop", Some(1)).unwrap();
    tell(&mut save, "special", Size::Huge, &[fact]);
    let mut other = result("strong", "weak", (1, 0), 500);
    other.due.id.number = 6;
    let mut own = result("us", "strong", (1, 0), 500);
    own.due.id.number = 7;
    let day = [other, own];
    assert_eq!(told(&mut save, &day).pop().unwrap(), "special");
}

// spec: STRY-002
#[test]
fn a_run_with_only_a_paragraph_was_told_too() {
    let mut save = save(&THREE_WINS);
    let winning: StorylineId = "storyline:winning".parse().unwrap();
    let paragraph = rule(Place::Detail, Subject::Storyline(winning.clone()));
    add(&mut save.news, "more_winning", paragraph, &[Gap::STREAK]);
    let won = result("us", "strong", (1, 0), 300);
    let mut stories = || {
        let article = written(&mut save, from_ref(&won)).remove(0);
        save.news.note(&article);
        save.results.insert(0, (won.due.game.clone(), won.score));
        let all = of_match(&article).storylines.iter();
        all.map(|one| (one.id.to_string(), one.run))
            .collect::<Vec<_>>()
    };
    let upset = ("storyline:upset".to_owned(), None);
    let run = (winning.to_string(), Some(4));
    assert_eq!(stories(), [upset.clone(), run]);
    assert_eq!(stories(), [upset]);
}

// spec: STRY-003
#[test]
fn a_comeback_in_the_series_leads_the_article() {
    let after = |winners: [bool; 5]| {
        let mut save = save(&[]);
        let led = NewsFact::named("LoserLed", Some(2)).unwrap();
        tell(&mut save, "comeback", Size::Huge, &[led]);
        let games = winners.map(|has_first_won| GameRecord {
            has_first_won,
            ..game()
        });
        let mut won = result("us", "weak", (2, 1), 600);
        won.due.game.best_of = BestOf::new(5).unwrap();
        won.score = Score::new(won.due.game.best_of, 3, 2).unwrap();
        won.games = GameRecords::Moba(games.into());
        told_title(&mut save, &won)
    };
    assert_eq!(after([false, false, true, true, true]), "comeback");
    assert_eq!(after([false, true, false, true, true]), "close");
}

// spec: STRY-006
#[test]
fn a_new_storyline_needs_only_facts_and_words() {
    let title = |last, kills| {
        let before = [("2027-01-16", "team:us", "team:weak", Some(last))];
        let mut save = save(&before);
        let facts = [fact("LoserWonLast"), fact("Pentakill")];
        tell(&mut save, "revenge_of_one", Size::Historic, &facts);
        let mut won = result("us", "weak", (1, 0), 600);
        let mut played = game();
        played.teams.0.players = vec![line("bia", kills, Mark::Awesome)];
        won.games = GameRecords::Moba(vec![played]);
        told_title(&mut save, &won)
    };
    assert_eq!(title((0, 1), 9), "revenge_of_one");
    assert_eq!(title((1, 0), 9), "any");
    assert_eq!(title((0, 1), 8), "any");
}
