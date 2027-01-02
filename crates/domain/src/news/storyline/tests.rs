// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

use super::{BadStoryline, Fit, Size, Storyline, StorylineId, Told, worth_telling};
use crate::news::listed::Party;
use crate::{Count, TeamFact};

fn count(number: i64) -> Count {
    Count::new(number).unwrap()
}

fn id(name: &str) -> StorylineId {
    format!("storyline:{name}").parse().unwrap()
}

fn storyline(size: Size, facts: &[TeamFact], before: &[&str]) -> Storyline<TeamFact> {
    let before = before.iter().map(|name| id(name)).collect();
    Storyline::new(size, facts.to_vec(), before).unwrap()
}

const fn told(article: u32, run: Option<usize>) -> Told {
    Told { article, run }
}

type Known = (StorylineId, Storyline<TeamFact>, Option<Told>);

/// The storylines that lead, by their names, when these facts are true.
fn chosen(all: &[Known], is_true: &[TeamFact], run: Option<usize>, seed: u64) -> String {
    let fits = |facts: &[TeamFact]| {
        let fits = facts.iter().all(|fact| is_true.contains(fact));
        fits.then_some(Fit { subject: (), run })
    };
    let told = |of: &StorylineId, _: &Storyline<TeamFact>, (): &()| {
        let mut known = all.iter();
        known.find(|(id, ..)| id == of).and_then(|(.., told)| *told)
    };
    let each = all.iter().map(|(id, one, _)| (id, one));
    let found = worth_telling(each, fits, told, &mut ChaCha8Rng::seed_from_u64(seed));
    let names = found
        .iter()
        .map(|(id, _)| id.to_string().replace("storyline:", ""));
    names.collect::<Vec<_>>().join(" ")
}

const FACTS: [TeamFact; 3] = [TeamFact::Upset, TeamFact::Rivals, TeamFact::WinnerFirst];

#[test]
fn the_biggest_storyline_leads() {
    let [upset, rivals, first] = FACTS;
    let all = [
        (id("small"), storyline(Size::Small, &[first], &[]), None),
        (
            id("huge"),
            storyline(Size::Huge, &[upset, rivals], &[]),
            None,
        ),
        (id("big"), storyline(Size::Big, &[upset], &[]), None),
    ];
    assert_eq!(chosen(&all, &FACTS, None, 1), "huge big small");
    assert_eq!(chosen(&all, &[upset], None, 1), "big");
    assert_eq!(chosen(&all, &[], None, 1), "");
}

#[test]
fn of_the_same_size_the_one_told_longest_ago_leads() {
    let [upset, rivals, first] = FACTS;
    let all = [
        (
            id("late"),
            storyline(Size::Big, &[upset], &[]),
            Some(told(9, None)),
        ),
        (id("never"), storyline(Size::Big, &[rivals], &[]), None),
        (
            id("early"),
            storyline(Size::Big, &[first], &[]),
            Some(told(2, None)),
        ),
    ];
    assert_eq!(chosen(&all, &FACTS, None, 1), "never early late");
}

#[test]
fn chance_decides_between_equal_ones() {
    let [upset, rivals, _] = FACTS;
    let all = [
        (id("a"), storyline(Size::Big, &[upset], &[]), None),
        (id("b"), storyline(Size::Big, &[rivals], &[]), None),
    ];
    let first: std::collections::BTreeSet<String> = (0..20)
        .map(|seed| chosen(&all, &FACTS, None, seed))
        .collect();
    assert_eq!(first.len(), 2);
}

// spec: STRY-001
#[test]
fn a_storyline_can_replace_another() {
    let fell = TeamFact::LoserHadWon(count(6));
    let last = TeamFact::WinnerInLast(count(2));
    let all = [
        (id("falls"), storyline(Size::Huge, &[fell], &[]), None),
        (
            id("to_last"),
            storyline(Size::Huge, &[fell, last], &["falls"]),
            None,
        ),
        (
            id("upset"),
            storyline(Size::Big, &[TeamFact::Upset], &[]),
            None,
        ),
    ];
    assert_eq!(
        chosen(&all, &[fell, last, TeamFact::Upset], None, 1),
        "to_last upset"
    );
    assert_eq!(
        chosen(&all, &[fell, TeamFact::Upset], None, 1),
        "falls upset"
    );
}

// spec: STRY-008
#[test]
fn a_title_leads_before_everything_else() {
    let fell = TeamFact::LoserHadWon(count(6));
    let all = [
        (id("falls"), storyline(Size::Huge, &[fell], &[]), None),
        (
            id("title"),
            storyline(Size::Historic, &[TeamFact::Final], &[]),
            Some(told(9, None)),
        ),
    ];
    assert_eq!(
        chosen(&all, &[fell, TeamFact::Final], None, 1),
        "title falls"
    );
}

// spec: STRY-002
#[test]
fn a_run_comes_back_when_it_is_three_longer() {
    let won = TeamFact::WinnerWon(count(6));
    let all = [(
        id("run"),
        storyline(Size::Big, &[won], &[]),
        Some(told(4, Some(6))),
    )];
    let is_told = |run| !chosen(&all, &[won], Some(run), 1).is_empty();
    assert_eq!([7, 8, 9, 10].map(is_told), [false, false, true, true]);
    // It ended, and another one is as long now.
    assert!(is_told(6));
}

// spec: STRY-007
#[test]
fn facts_that_exclude_each_other_make_no_storyline() {
    let new = |facts: &[TeamFact]| {
        Storyline::new(Size::Big, facts.to_vec(), [].into()).map(|one| one.facts().len())
    };
    let (three, six) = (count(3), count(6));
    assert_eq!(new(&[]), Err(BadStoryline::NoFacts));
    let twice = [TeamFact::WinnerWon(three), TeamFact::WinnerWon(six)];
    assert_eq!(new(&twice), Err(BadStoryline::Twice(twice[0])));
    for (one, other) in [
        (TeamFact::Sweep, TeamFact::LastGame),
        (TeamFact::Sweep, TeamFact::LoserLed(three)),
        (TeamFact::WinnerWon(three), TeamFact::WinnerHadLost(six)),
        (TeamFact::LoserLost(three), TeamFact::LoserHadWon(six)),
        (TeamFact::LoserWonLast, TeamFact::WinnerWonLast(three)),
        (TeamFact::FirstTitle, TeamFact::TitleAgain),
    ] {
        assert_eq!(new(&[one, other]), Err(BadStoryline::Never(one, other)));
        assert_eq!(new(&[other, one]), Err(BadStoryline::Never(other, one)));
    }
    assert_eq!(new(&[TeamFact::LastGame, TeamFact::LoserLed(three)]), Ok(2));
    let huge = storyline(Size::Huge, &[TeamFact::Final], &[]);
    assert_eq!(huge.size(), Size::Huge);
    assert_eq!((huge.before().len(), huge.party()), (0, Party::Winner));
    let fell = storyline(Size::Big, &[TeamFact::LoserOut], &["other"]);
    assert_eq!((fell.before().len(), fell.party()), (1, Party::Loser));
}
