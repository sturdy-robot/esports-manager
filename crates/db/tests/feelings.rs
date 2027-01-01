// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How the players feel, what they are like, and the talks they ask for.

#[cfg(test)]
mod small;
#[cfg(test)]
mod tamper;

use std::collections::BTreeMap;
use std::path::Path;

use app::{Ending, KeptTalk, NotMoved, Save, Step, Talk, Timeline, first_characters};
use db::Saves;
use domain::{Approach, Date, Morale, Outcome, PlayerId, Topic, Trust};
use helper::{FIRST, career, step, take};
use small::{now, world};
use tamper::tamper;

#[cfg(test)]
mod helper {
    use std::io;

    use app::Careers;
    use db::Stamp;

    use super::{NotMoved, Path, Save, Saves, Step, Timeline, small};

    /// The first save of the career.
    pub(crate) const FIRST: &str = "0000000000000001-100.sqlite";

    #[expect(clippy::unnecessary_wraps, reason = "asking the system can fail")]
    const fn stamp() -> io::Result<Stamp> {
        Ok(Stamp {
            career: 1,
            seed: 7,
            made: 100,
        })
    }

    pub(crate) fn career(folder: &Path) -> Saves {
        let saves = Saves::resume(folder.to_owned(), stamp);
        if saves.ask(Save::now).unwrap().is_none() {
            let (world, now) = (small::world(), small::now());
            saves
                .begin(&world, &small::coach(), &small::drawn(), &now)
                .unwrap();
        }
        saves
    }

    /// A step on the first day that changes nothing.
    pub(crate) fn step() -> Step {
        Step::on(small::now().today)
    }

    /// Takes one step.
    pub(crate) fn take(saves: &Saves, step: Step) -> Result<(), NotMoved> {
        let mut steps = vec![step];
        saves.advance(&mut |_| Ok(steps.pop()))
    }
}

#[cfg(test)]
fn a_player(id: &str) -> PlayerId {
    id.parse().unwrap()
}

#[test]
fn a_save_keeps_how_each_player_feels() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let feelings = |saves: &Saves| {
        let morale = saves.ask(Save::morale).unwrap().unwrap();
        (morale, saves.ask(Save::trust).unwrap().unwrap())
    };
    assert_eq!(feelings(&saves), (BTreeMap::new(), BTreeMap::new()));
    let changed = Step {
        morale: [(a_player("player:a"), Morale::new(64).unwrap())].into(),
        trust: [(a_player("player:b"), Trust::new(41).unwrap())].into(),
        ..step()
    };
    take(&saves, changed.clone()).unwrap();
    let expected = (changed.morale, changed.trust);
    assert_eq!(feelings(&saves), expected);
    drop(saves);
    let saves = career(home.path());
    assert_eq!(feelings(&saves), expected);
    let back = Step {
        morale: [(a_player("player:a"), Morale::OKAY)].into(),
        trust: [(a_player("player:b"), Trust::START)].into(),
        ..step()
    };
    take(&saves, back).unwrap();
    assert_eq!(feelings(&saves), (BTreeMap::new(), BTreeMap::new()));
}

// spec: PLYR-015
#[test]
fn a_save_keeps_what_each_player_is_like() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let world = world();
    let effects = &world.backgrounds[&small::coach().background].effects;
    for (id, listener) in first_characters(&world, effects, &now(), 7) {
        let kept = saves.ask(|save| save.personality(&id)).unwrap().unwrap();
        assert_eq!(kept, listener.personality);
    }
    let nobody = saves.ask(|save| save.personality(&a_player("player:nobody")));
    assert!(nobody.is_err());
}

#[cfg(test)]
fn talk(topic: Topic) -> Talk {
    Talk {
        player: a_player("player:a"),
        topic,
        rival: "team:them".parse().unwrap(),
        asked: now().today,
    }
}

// spec: TALK-002
#[test]
fn a_save_keeps_talks_and_how_they_end() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let mut expected = Vec::new();
    let endings = [
        (Some(Approach::Listen), Outcome::Great),
        (Some(Approach::Encourage), Outcome::Good),
        (Some(Approach::BeDirect), Outcome::Cold),
        (Some(Approach::DemandMore), Outcome::Bad),
        (None, Outcome::Ignored),
    ];
    let topics = [Topic::LosingStreak, Topic::SurpriseWin];
    for ((number, (approach, outcome)), topic) in (1..).zip(endings).zip(topics.iter().cycle()) {
        let asked = Step {
            asked: Some(talk(*topic)),
            ..step()
        };
        take(&saves, asked).unwrap();
        let kept = KeptTalk {
            number,
            talk: talk(*topic),
            ending: None,
        };
        let talks = saves.ask(Save::talks).unwrap().unwrap();
        assert_eq!(talks.last(), Some(&kept));
        let ending = Ending {
            day: "2026-11-18".parse::<Date>().unwrap(),
            approach,
            outcome,
        };
        let over = || Step {
            endings: vec![(number, ending)],
            ..step()
        };
        take(&saves, over()).unwrap();
        // It can't end twice.
        assert_eq!(take(&saves, over()), Err(NotMoved::Refused));
        expected.push(KeptTalk {
            ending: Some(ending),
            ..kept
        });
    }
    drop(saves);
    let saves = career(home.path());
    assert_eq!(saves.ask(Save::talks).unwrap().unwrap(), expected);
}

#[test]
fn a_change_of_someone_else_is_not_kept() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let nobody = || a_player("player:nobody");
    for changed in [
        Step {
            morale: [(nobody(), Morale::OKAY)].into(),
            ..step()
        },
        Step {
            trust: [(nobody(), Trust::START)].into(),
            ..step()
        },
    ] {
        assert_eq!(take(&saves, changed), Err(NotMoved::Refused));
    }
}

#[test]
fn damaged_values_are_named() {
    let home = tempfile::tempdir().unwrap();
    let saves = career(home.path());
    let file = home.path().join(FIRST);
    tamper(
        &file,
        "INSERT INTO talks VALUES (1, 'player:a', 'surprise_win', 'team:them', '2026-11-16', \
         '2026-11-17', 'listen', 'good')",
    );
    let detail = |change: &str, ask: &dyn Fn(&mut dyn Save) -> Option<app::BrokenSave>| {
        tamper(&file, &format!("UPDATE {change}"));
        saves
            .ask(|save| Ok(ask(save)))
            .unwrap()
            .unwrap()
            .unwrap()
            .detail
    };
    let morale = |save: &mut dyn Save| save.morale().err();
    let trust = |save: &mut dyn Save| save.trust().err();
    let like = |save: &mut dyn Save| save.personality(&a_player("player:a")).err();
    let talks = |save: &mut dyn Save| save.talks().err();
    for (change, ask, expected) in [
        (
            "players SET morale = 101",
            &morale as &dyn Fn(&mut dyn Save) -> _,
            "the morale of player:a",
        ),
        ("players SET trust = -1", &trust, "the trust of player:a"),
        ("personalities SET ego = 0", &like, "the ego of player:a"),
        ("talks SET topic = 'rain'", &talks, "the topic of talk 1"),
        (
            "talks SET topic = 'surprise_win', approach = 'shout'",
            &talks,
            "the approach of talk 1",
        ),
        (
            "talks SET approach = NULL, outcome = 'meh'",
            &talks,
            "the outcome of talk 1",
        ),
    ] {
        let detail = detail(change, ask);
        assert!(detail.contains(expected), "{detail}");
    }
}
