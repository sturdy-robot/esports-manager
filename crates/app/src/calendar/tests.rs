// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{Places, TeamId, Tournament};

use super::next_season;
use crate::taunts::finals_won;
use crate::test_world::career::{Career, play_until, whole};
use crate::test_world::{cup, event, key, part};
use crate::{KeptMatch, Save, Step, tournament_page, tournaments};

const US: [&str; 3] = ["team:us", "team:strong", "team:weak"];

/// The matches of a split in a season.
fn matches(career: &Career, tournament: &str, split: &str, season: u16) -> Vec<KeptMatch> {
    let id = format!("tournament:{tournament}").parse().unwrap();
    let mut save = career.save.borrow_mut();
    save.season_matches(&id, &key(split), season).unwrap()
}

/// The winner and the loser of the last match of a split.
fn finalists(career: &Career, tournament: &str, split: &str, season: u16) -> [TeamId; 2] {
    let all = matches(career, tournament, split, season);
    let final_match = all.last().unwrap();
    let (first, second) = final_match.game.teams.clone();
    let (won, lost) = final_match.score.unwrap().games();
    if won > lost {
        [first, second]
    } else {
        [second, first]
    }
}

fn teams(one: &KeptMatch) -> [TeamId; 2] {
    let (first, second) = one.game.teams.clone();
    [first, second]
}

fn day_known(career: &Career, tournament: &str) -> Vec<String> {
    let is_in = |step: &Step| {
        let mut new = step.new_matches.iter();
        new.any(|one| one.id.tournament.to_string() == format!("tournament:{tournament}"))
    };
    let steps = career.steps.borrow();
    let days = steps.iter().filter(|step| is_in(step));
    days.map(|step| step.today.to_string()).collect()
}

// spec: COMP-001
#[test]
fn an_event_waits_for_the_league_that_fills_it() {
    for seed in 0..8 {
        let open = event("Open", "2027-05-01", &[("cup/one", 1, 2)]);
        let career = whole(
            [("tournament:cup", cup(US)), ("tournament:open", open)],
            seed,
        );
        assert_eq!(matches(&career, "open", "open", 1), []);
        play_until(&career, "2027-05-02");
        let all = matches(&career, "open", "open", 1);
        let [only] = &all[..] else {
            panic!("{all:?}");
        };
        assert_eq!(teams(only), finalists(&career, "cup", "one", 1), "{seed}");
        assert!(only.score.is_some());
        // The user's own final ends in the middle of the day.
        let days = day_known(&career, "open");
        assert!(
            matches!(&days[..], [day] if ["2027-03-20", "2027-03-21"].contains(&day.as_str())),
            "{days:?}"
        );
    }
}

// spec: COMP-001
#[test]
fn one_event_can_lead_to_another() {
    // The stage of a split can also be over before the split is.
    let early = event("Early", "2027-03-06", &[("cup/one/all", 2, 3)]);
    let last = event(
        "Last",
        "2027-05-01",
        &[("early/early", 1, 1), ("cup/one", 1, 1)],
    );
    for seed in 0..8 {
        let career = whole(
            [
                ("tournament:cup", cup(US)),
                ("tournament:early", early.clone()),
                ("tournament:last", last.clone()),
            ],
            seed,
        );
        play_until(&career, "2027-05-02");
        let early = &matches(&career, "early", "early", 1)[0];
        let all = matches(&career, "last", "last", 1);
        let [won_early, _] = finalists(&career, "early", "early", 1);
        let [won_cup, _] = finalists(&career, "cup", "one", 1);
        assert_eq!(teams(&all[0]), [won_early, won_cup], "{seed}");
        // The best team of the table didn't play in the early event.
        let table = matches(&career, "cup", "one", 1);
        let best = table.iter().find(|one| one.stage == key("best")).unwrap();
        let waited = teams(best).into_iter();
        let waited: Vec<TeamId> = waited.filter(|team| !teams(early).contains(team)).collect();
        assert_eq!(waited.len(), 1, "{seed}");
    }
}

/// The cup, whose next season has these teams.
fn with_next(sources: &[(&str, i64, i64)]) -> Tournament {
    let count = |place| domain::Count::new(place).unwrap();
    let sources = sources.iter().map(|(of, from, to)| Places {
        of: part(of),
        from: count(*from),
        to: count(*to),
    });
    Tournament {
        next_season: Some(sources.collect()),
        ..cup(US)
    }
}

// spec: COMP-009
#[test]
fn the_next_season_has_the_same_rules_on_later_days() {
    let open = event("Open", "2027-10-02", &[("cup/two", 1, 2)]);
    let career = whole([("tournament:cup", cup(US)), ("tournament:open", open)], 5);
    play_until(&career, "2030-12-01");
    let days = |split, season| {
        let all = matches(&career, "cup", split, season);
        assert!(all.iter().all(|one| one.score.is_some()), "{season}");
        (all[0].game.date.to_string(), all.len())
    };
    for (season, first) in (1..).zip(["2027-01-16", "2028-01-15", "2029-01-13", "2030-01-19"]) {
        let (day, count) = days("one", season);
        assert_eq!(day, first);
        // A tie can need more than these.
        assert!(count >= 5, "{count}");
        assert!(days("two", season).1 >= 5);
        let open = matches(&career, "open", "open", season);
        assert_eq!(teams(&open[0]), finalists(&career, "cup", "two", season));
    }
    // Each season has a draw of its own.
    let order = |season| {
        let all = matches(&career, "cup", "one", season);
        let games = all.iter().take(3);
        games.map(|one| one.game.teams.clone()).collect::<Vec<_>>()
    };
    assert!((2..=4).any(|season| order(season) != order(1)));
    // It begins on the day that the year does.
    let steps = career.steps.borrow();
    let new = steps.iter().filter_map(|step| {
        let season = step.new_season.as_ref()?;
        Some((season.number, step.today.to_string()))
    });
    let expected = [(2, "2028-01-03"), (3, "2029-01-01"), (4, "2030-01-07")];
    let expected = expected.map(|(number, day)| (number, day.to_owned()));
    assert_eq!(new.collect::<Vec<_>>(), expected);
}

// spec: COMP-009
#[test]
fn places_can_decide_who_plays_next_season() {
    let sources = [("cup/two", 3, 3), ("open/open", 1, 2)];
    let open = event("Open", "2027-10-02", &[("cup/two", 1, 2)]);
    let tournaments = || {
        [
            ("tournament:cup", with_next(&sources)),
            ("tournament:open", open.clone()),
        ]
    };
    for seed in 0..4 {
        let career = whole(tournaments(), seed);
        play_until(&career, "2028-02-01");
        let [first, second] = finalists(&career, "open", "open", 1);
        let id = "tournament:cup".parse().unwrap();
        let now = career.save.borrow_mut().tournament(&id).unwrap().unwrap();
        let teams = now.tournament.teams.as_slice().to_vec();
        assert_eq!(teams[1..], [first, second], "{seed}");
        assert!(!teams[1..].contains(&teams[0]));
    }
}

#[test]
fn a_damaged_save_ends_with_an_error() {
    for sources in [
        // Nobody played it, and it doesn't have so many places.
        &[("cup/two", 1, 3)][..],
        &[("none/one", 1, 3)],
        &[("cup/none", 1, 3)],
    ] {
        let career = whole([("tournament:cup", with_next(sources))], 1);
        let broken = next_season(&mut *career.save.borrow_mut(), &[]).unwrap_err();
        assert_eq!(
            broken.detail,
            "a place is not decided in the next season of tournament:cup"
        );
    }
    // Two of three teams in both, so at least one is the same.
    let twice = with_next(&[("cup/one", 1, 2), ("cup/two", 1, 2)]);
    let career = whole([("tournament:cup", twice)], 1);
    play_until(&career, "2027-10-01");
    let broken = next_season(&mut *career.save.borrow_mut(), &[]).unwrap_err();
    assert!(broken.detail.contains(" is twice in the next season of"));
}

#[test]
fn a_circle_never_ends_the_game() {
    let first = event("First", "2027-05-01", &[("second/second", 1, 2)]);
    let second = event("Second", "2027-05-01", &[("first/first", 1, 2)]);
    let career = whole(
        [
            ("tournament:cup", cup(US)),
            ("tournament:first", first),
            ("tournament:second", second),
        ],
        1,
    );
    play_until(&career, "2027-06-01");
    assert_eq!(matches(&career, "first", "first", 1), []);
    assert_eq!(matches(&career, "second", "second", 1), []);
}

// spec: COMP-001
#[test]
fn a_table_of_an_event_has_the_teams_that_came() {
    let open = event("Open", "2027-05-01", &[("cup/one", 1, 3)]);
    let career = whole([("tournament:cup", cup(US)), ("tournament:open", open)], 2);
    let page = || {
        let mut save = career.save.borrow_mut();
        let page = tournament_page(&mut *save, "tournament:open", None);
        page.unwrap().unwrap()
    };
    let lines = |page: &crate::TournamentPage| {
        let table = page.stages[0].round_robin.as_ref().unwrap();
        let lines = table.table.iter().flat_map(|group| &group.lines);
        lines
            .map(|line| (line.won, line.lost, line.team.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(lines(&page()), []);
    let all = tournaments(&mut *career.save.borrow_mut()).unwrap();
    let teams: Vec<(&str, u32)> = all
        .iter()
        .map(|one| (&*one.tournament.id, one.teams))
        .collect();
    assert_eq!(teams, [("tournament:cup", 3), ("tournament:open", 3)]);
    play_until(&career, "2027-04-01");
    assert_eq!(lines(&page()).len(), 3);
    play_until(&career, "2027-05-20");
    let all = matches(&career, "open", "open", 1);
    assert!(all.len() >= 3 && all.iter().all(|one| one.score.is_some()));
    let page = page();
    let (lines, known) = (lines(&page), page.teams.len());
    assert_eq!((lines.len(), known), (3, 3));
    let (won, lost) = lines
        .iter()
        .fold((0, 0), |(won, lost), line| (won + line.0, lost + line.1));
    assert_eq!((won, lost), (3, 3));
    assert!(lines.iter().all(|line| page.teams.contains_key(&line.2)));
}

#[test]
fn finals_of_last_season_still_count() {
    let pairs = US.map(|one| US.map(|other| (one, other))).concat();
    let mut across = 0;
    for seed in 0..6 {
        let career = whole([("tournament:cup", cup(US))], seed);
        play_until(&career, "2028-12-01");
        // The newest comes first.
        let splits = [("two", 2), ("one", 2), ("two", 1), ("one", 1)];
        let finals = splits.map(|(split, season)| finalists(&career, "cup", split, season));
        for (one, other) in &pairs {
            let [one, other]: [TeamId; 2] = [one, other].map(|id| id.parse().unwrap());
            let won = |finals: &[[TeamId; 2]]| {
                let all = finals.iter();
                let between = all.filter(|last| last.contains(&one) && last.contains(&other));
                between.take_while(|last| last[0] == one).count()
            };
            if one == other {
                continue;
            }
            let expected = won(&finals);
            let found = finals_won(&mut *career.save.borrow_mut(), (&one, &other));
            assert_eq!(found, Ok(expected), "{seed} {one} {other}");
            across += usize::from(expected > won(&finals[..2]));
        }
    }
    assert!(across > 0);
}
