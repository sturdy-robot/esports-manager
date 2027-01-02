// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use super::{Candidate, has_satire, satire, scene_for};
use crate::{Count, NewsKind, Scene, TeamFact};

fn random(seed: u64) -> ChaCha8Rng {
    ChaCha8Rng::seed_from_u64(seed)
}

#[test]
fn satire_comes_about_once_a_week() {
    let days = (0..7000).filter(|seed| has_satire(&mut random(*seed)));
    let count = days.count();
    assert!((900..1100).contains(&count), "{count}");
}

#[test]
fn satire_takes_turns() {
    let story = |id, last_used| Candidate {
        id,
        thing: (),
        last_used,
    };
    let all = [story("late", Some(8)), story("early", Some(2))];
    assert_eq!(satire(all, &mut random(1)), Some("early"));
    let with_new = [all[0], all[1], story("new", None)];
    assert_eq!(satire(with_new, &mut random(1)), Some("new"));
    assert_eq!(satire::<&str>([], &mut random(1)), None);
}

fn count(number: i64) -> Count {
    Count::new(number).unwrap()
}

// spec: NEWS-008
#[test]
fn a_scene_fits_what_the_news_is_about() {
    let scene = |kind, when: &[TeamFact]| Scene {
        kind,
        when: when.to_vec(),
    };
    let scenes = [
        ("any", scene(NewsKind::Results, &[])),
        ("upset", scene(NewsKind::Results, &[TeamFact::Upset])),
        (
            "wins",
            scene(NewsKind::Results, &[TeamFact::WinnerWon(count(3))]),
        ),
        ("patch", scene(NewsKind::Patches, &[])),
    ];
    let shown = |kind, about: &[TeamFact]| {
        let scenes = scenes.iter().map(|(id, thing)| Candidate {
            id: *id,
            thing,
            last_used: None,
        });
        scene_for(scenes, kind, about, &mut random(1))
    };
    assert_eq!(shown(NewsKind::Results, &[]), Some("any"));
    assert_eq!(shown(NewsKind::Results, &[TeamFact::Sweep]), Some("any"));
    let final_upset = [TeamFact::Final, TeamFact::Upset];
    assert_eq!(shown(NewsKind::Results, &final_upset), Some("upset"));
    // Six in a row are also a run.
    let six = [TeamFact::WinnerWon(count(6))];
    assert_eq!(shown(NewsKind::Results, &six), Some("wins"));
    assert_eq!(shown(NewsKind::Patches, &[]), Some("patch"));
    assert_eq!(shown(NewsKind::Awards, &[]), None);
}

// spec: NEWS-009
#[test]
fn scenes_take_turns() {
    let plain: Scene<TeamFact> = Scene {
        kind: NewsKind::Transfers,
        when: Vec::new(),
    };
    let scene = |id, last_used| Candidate {
        id,
        thing: &plain,
        last_used,
    };
    let all = [scene("late", Some(8)), scene("early", Some(2))];
    let next = scene_for(all, NewsKind::Transfers, &[], &mut random(1));
    assert_eq!(next, Some("early"));
}
