// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use super::{Candidate, MatchFacts, Tone, has_satire, satire, scene_for, story_about};
use crate::{BestOf, Chance, MatchEvent, NewsKind, Occasion, Scene};

fn random(seed: u64) -> ChaCha8Rng {
    ChaCha8Rng::seed_from_u64(seed)
}

/// A match of one game that the better team won.
fn plain() -> MatchFacts {
    MatchFacts {
        chance: Chance::out_of_1000(600),
        best_of: BestOf::new(1).unwrap(),
        lost_games: 0,
        winner_streak: 1,
        loser_streak: 1,
        is_leader: false,
    }
}

fn of_three(lost_games: u8) -> MatchFacts {
    MatchFacts {
        best_of: BestOf::new(3).unwrap(),
        lost_games,
        ..plain()
    }
}

fn events(facts: &MatchFacts) -> Vec<MatchEvent> {
    let all = MatchEvent::ALL.into_iter();
    all.filter(|event| facts.has(*event)).collect()
}

#[test]
fn a_match_has_the_events_that_happened() {
    use MatchEvent::{Close, Leader, LosingStreak, Sweep, Upset, Win, WinningStreak};
    assert_eq!(events(&plain()), [Win]);
    assert_eq!(events(&of_three(0)), [Sweep, Win]);
    assert_eq!(events(&of_three(1)), [Close, Win]);
    let of_five = |lost_games| MatchFacts {
        best_of: BestOf::new(5).unwrap(),
        lost_games,
        ..plain()
    };
    assert_eq!(events(&of_five(1)), [Win]);
    assert_eq!(events(&of_five(2)), [Close, Win]);

    let with_chance = |times| MatchFacts {
        chance: Chance::out_of_1000(times),
        ..plain()
    };
    assert_eq!(events(&with_chance(349)), [Upset, Win]);
    assert_eq!(events(&with_chance(350)), [Win]);
    let streaks = |winner_streak, loser_streak| MatchFacts {
        winner_streak,
        loser_streak,
        ..plain()
    };
    assert_eq!(events(&streaks(3, 2)), [WinningStreak, Win]);
    assert_eq!(events(&streaks(2, 3)), [LosingStreak, Win]);
    let leader = MatchFacts {
        is_leader: true,
        ..plain()
    };
    assert_eq!(events(&leader), [Leader, Win]);
}

#[test]
fn a_story_about_a_streak_knows_how_long_it_is() {
    let facts = MatchFacts {
        winner_streak: 4,
        loser_streak: 6,
        ..plain()
    };
    let known = MatchEvent::ALL.map(|event| facts.streak(event));
    assert_eq!(known, [None, Some(4), Some(6), None, None, None, None]);
}

fn story(
    id: &'static str,
    event: MatchEvent,
    is_harsh: bool,
    last_used: Option<u32>,
) -> Candidate<&'static str, Occasion> {
    Candidate {
        id,
        thing: Occasion::Match { event, is_harsh },
        last_used,
    }
}

const ANYTIME: Candidate<&str, Occasion> = Candidate {
    id: "joke",
    thing: Occasion::Anytime,
    last_used: None,
};

#[test]
fn a_story_is_about_the_rarest_thing_that_happened() {
    let stories = [
        ANYTIME,
        story("win", MatchEvent::Win, false, None),
        story("sweep", MatchEvent::Sweep, false, Some(9)),
        story("upset", MatchEvent::Upset, false, None),
    ];
    let told = |facts| story_about(stories, &facts, Tone::Kind, &mut random(7));
    assert_eq!(told(of_three(0)), Some(("sweep", MatchEvent::Sweep)));
    assert_eq!(told(of_three(1)), Some(("win", MatchEvent::Win)));
    let only_upsets = [stories[0], stories[3]];
    let nothing = story_about(only_upsets, &plain(), Tone::Kind, &mut random(7));
    assert_eq!(nothing, None);
}

// spec: NEWS-013
#[test]
fn stories_take_turns() {
    let told = |used: [Option<u32>; 3]| {
        let [a, b, c] = used;
        let stories = [
            story("a", MatchEvent::Win, false, a),
            story("b", MatchEvent::Win, false, b),
            story("c", MatchEvent::Win, false, c),
        ];
        let told = |seed| story_about(stories, &plain(), Tone::Kind, &mut random(seed));
        (0..50)
            .filter_map(|seed| told(seed).map(|(id, _)| id))
            .collect::<BTreeSet<_>>()
    };
    // Each career begins with its own.
    assert_eq!(told([None, None, None]), ["a", "b", "c"].into());
    assert_eq!(told([Some(1), None, Some(2)]), ["b"].into());
    assert_eq!(told([Some(3), Some(1), Some(2)]), ["b"].into());
}

// spec: NEWS-014
#[test]
fn a_harsh_story_needs_a_harsh_tone() {
    let stories = [
        story("kind", MatchEvent::Sweep, false, Some(4)),
        story("harsh", MatchEvent::Win, true, Some(9)),
    ];
    let told = |tone| {
        let told = story_about(stories, &of_three(0), tone, &mut random(7));
        told.map(|(id, _)| id)
    };
    assert_eq!(told(Tone::Kind), Some("kind"));
    assert_eq!(told(Tone::Any), Some("kind"));
    assert_eq!(told(Tone::Harsh), Some("harsh"));
    let only = |tone| story_about([stories[1]], &plain(), tone, &mut random(7));
    assert_eq!(only(Tone::Kind), None);
    assert_eq!(only(Tone::Any), Some(("harsh", MatchEvent::Win)));
    let tame = story_about([stories[0]], &of_three(0), Tone::Harsh, &mut random(7));
    assert_eq!(tame, Some(("kind", MatchEvent::Sweep)));
}

#[test]
fn satire_comes_about_once_a_week() {
    let mut dice = random(7);
    let days = (0..7000).filter(|_| has_satire(&mut dice)).count();
    assert!((900..1100).contains(&days), "{days}");
    let win = story("win", MatchEvent::Win, false, None);
    assert_eq!(satire([win, ANYTIME], &mut dice), Some("joke"));
    assert_eq!(satire([win], &mut dice), None);
}

#[test]
fn a_scene_fits_its_story() {
    let scene = |id, thing, last_used| Candidate {
        id,
        thing,
        last_used,
    };
    let scenes = [
        scene("arena", Scene::Of(NewsKind::Results), Some(2)),
        scene("desk", Scene::Of(NewsKind::Results), Some(1)),
        scene("upset", Scene::When(MatchEvent::Upset), Some(3)),
        scene("bush", Scene::Of(NewsKind::Satire), None),
    ];
    let shown = |occasion| scene_for(scenes, occasion, &mut random(7));
    let about = |event| Occasion::Match {
        event,
        is_harsh: false,
    };
    // spec: NEWS-008
    assert_eq!(shown(about(MatchEvent::Upset)), Some("upset"));
    // spec: NEWS-009
    assert_eq!(shown(about(MatchEvent::Win)), Some("desk"));
    assert_eq!(shown(Occasion::Anytime), Some("bush"));
    let none = scene_for([scenes[3]], about(MatchEvent::Win), &mut random(7));
    assert_eq!(none, None);
}
