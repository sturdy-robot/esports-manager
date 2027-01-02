// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::TeamId;

use crate::test_world::career::{Career, play_until, whole};
use crate::test_world::{cup, event, key};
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
