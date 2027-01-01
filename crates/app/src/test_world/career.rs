// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A career in memory for tests.

use std::cell::RefCell;
use std::collections::BTreeMap;

use domain::{BestOf, Match};

use super::{content, key, player, world};
use crate::save::fake::OneTeam;
use crate::{
    DueMatch, KeptMatch, KeptTalk, MatchId, NotMoved, NotSaved, Plan, PlayedMatch, Step, Timeline,
};

/// A career whose steps a test can look at.
pub(crate) struct Career {
    pub(crate) save: RefCell<OneTeam>,
    pub(crate) steps: RefCell<Vec<Step>>,
    /// The disk is full after this many steps.
    pub(crate) space: usize,
    /// Says that it keeps each step, and doesn't.
    pub(crate) forgets: bool,
}

impl Timeline for Career {
    fn advance(&self, plan: Plan<'_>) -> Result<(), NotMoved> {
        let mut save = self.save.borrow_mut();
        while let Some(step) = plan(&mut *save)? {
            self.keep(&mut save, step)?;
        }
        Ok(())
    }
}

impl Career {
    fn keep(&self, save: &mut OneTeam, step: Step) -> Result<(), NotSaved> {
        if self.steps.borrow().len() == self.space {
            return Err(NotSaved::Full);
        }
        if self.forgets {
            self.steps.borrow_mut().push(step);
            return Ok(());
        }
        save.now.today = step.today;
        save.due.extend(step.new_matches.clone());
        for one in &step.new_matches {
            let split = save.matches.entry(one.id.split.clone()).or_default();
            split.push(KeptMatch {
                stage: one.id.stage.clone(),
                number: one.id.number,
                game: one.game.clone(),
                score: None,
            });
        }
        for PlayedMatch { id, score, games } in &step.results {
            let kept = save.matches.get_mut(&id.split).into_iter().flatten();
            let mut kept = kept.filter(|one| one.stage == id.stage && one.number == id.number);
            if let Some(kept) = kept.next() {
                kept.score = Some(*score);
            }
            let due = save.due.iter().find(|due| due.id == *id).unwrap();
            let game = due.game.clone();
            save.results.insert(0, (game, *score));
            save.games.push((id.clone(), games.clone()));
        }
        let is_over = |due: &DueMatch| step.results.iter().any(|one| one.id == due.id);
        save.due.retain(|due| !is_over(due));
        save.morale.extend(step.morale.clone());
        save.trust.extend(step.trust.clone());
        for (number, ending) in &step.endings {
            let kept = save.talks.iter_mut().find(|kept| kept.number == *number);
            kept.unwrap().ending = Some(*ending);
        }
        if let Some(talk) = step.asked.clone() {
            let number = u32::try_from(save.talks.len()).unwrap() + 1;
            save.talks.push(KeptTalk {
                number,
                talk,
                ending: None,
            });
        }
        for article in &step.articles {
            let choices = &mut save.news;
            choices.last_article += 1;
            let used = Some(choices.last_article);
            choices.stories.get_mut(&article.story).unwrap().1 = used;
            if let Some(scene) = &article.scene {
                choices.scenes.get_mut(scene).unwrap().1 = used;
            }
        }
        self.steps.borrow_mut().push(step);
        Ok(())
    }
}

/// A match is written as `2027-02-13 us them`. It starts on a Wednesday.
pub(crate) fn career(matches: &[&str]) -> Career {
    let content = content([
        ("player:ana", player("Ana", "2006-03-14", "team:us", 80)),
        ("player:bia", player("Bia", "2006-03-14", "team:weak", 70)),
    ]);
    let mut save = OneTeam::us(None, content);
    let teams = world().teams;
    save.rivals = teams.into_iter().collect::<BTreeMap<_, _>>();
    save.due = (1..)
        .zip(matches)
        .map(|(number, text)| {
            let [date, first, second] = text.split(' ').collect::<Vec<_>>()[..] else {
                panic!("{text}");
            };
            let team = |name| format!("team:{name}").parse().unwrap();
            DueMatch {
                id: id("cup", number),
                game: Match {
                    date: date.parse().unwrap(),
                    best_of: BestOf::new(3).unwrap(),
                    teams: (team(first), team(second)),
                },
            }
        })
        .collect();
    Career {
        save: RefCell::new(save),
        steps: RefCell::new(Vec::new()),
        space: 100,
        forgets: false,
    }
}

pub(crate) fn id(tournament: &str, number: u16) -> MatchId {
    MatchId {
        tournament: format!("tournament:{tournament}").parse().unwrap(),
        split: key("one"),
        stage: key("all"),
        season: 1,
        number,
    }
}

impl Career {
    pub(crate) fn today(&self) -> String {
        self.save.borrow().now.today.to_string()
    }

    /// The day after each step, and the numbers of the matches in it.
    pub(crate) fn days(&self) -> Vec<(String, Vec<u16>)> {
        let day = |step: &Step| {
            let played = step.results.iter().map(|one| one.id.number);
            (step.today.to_string(), played.collect())
        };
        self.steps.borrow().iter().map(day).collect()
    }
}
