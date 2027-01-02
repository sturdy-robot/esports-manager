// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A career in memory for tests.

use std::cell::RefCell;
use std::collections::BTreeMap;

use domain::{BestOf, Match, Tournament};

use super::{content, key, player, world};
use crate::save::fake::OneTeam;
use crate::{
    DueMatch, FIRST_SEASON, KeptMatch, KeptTalk, KeptTournament, MatchId, NewSeason, NotMoved,
    NotSaved, Plan, PlayedMatch, Step, Timeline, World, first_draws, go_on, play_match,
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
        if let Some(NewSeason { number, teams }) = step.new_season.clone() {
            let teams = teams.into_iter();
            save.teams
                .extend(teams.map(|(id, teams)| ((id, number), teams)));
        }
        for one in &step.new_matches {
            know(save, one);
        }
        for PlayedMatch { id, score, games } in &step.results {
            let kept = split_of(save, id).iter_mut();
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
        save.talks.extend(step.held.clone());
        if let Some((article, response)) = step.response {
            let kept = save.taunts.iter_mut().find(|one| one.article == article);
            kept.unwrap().response = Some(response);
        }
        for article in &step.articles {
            save.news.note(article);
        }
        self.steps.borrow_mut().push(step);
        Ok(())
    }
}

/// The matches of the same split and season.
fn split_of<'a>(save: &'a mut OneTeam, id: &MatchId) -> &'a mut Vec<KeptMatch> {
    if id.season == FIRST_SEASON {
        return save.matches.entry(id.split.clone()).or_default();
    }
    let split = (id.tournament.clone(), id.split.clone(), id.season);
    save.later.entry(split).or_default()
}

/// A career with these tournaments, in which the teams are as good as each other.
pub(crate) fn whole<const COUNT: usize>(
    tournaments: [(&str, Tournament); COUNT],
    seed: u64,
) -> Career {
    let tournaments = tournaments.map(|(id, one)| (id.parse().unwrap(), one));
    let world = World {
        tournaments: tournaments.into(),
        ..world()
    };
    let equal = |id, team| (id, player("Ana", "2006-03-14", team, 75));
    let content = content([
        equal("player:ana", "team:us"),
        equal("player:bia", "team:weak"),
        equal("player:caio", "team:strong"),
    ]);
    let career = Career {
        space: 10_000,
        ..career(&[])
    };
    {
        let mut save = career.save.borrow_mut();
        save.content = content;
        save.seed = seed;
        save.now.today = "2027-01-14".parse().unwrap();
        for one in first_draws(&world, seed) {
            know(&mut save, &one);
        }
        let kept = world.tournaments.into_iter().map(|(id, tournament)| {
            let (region, logo) = (None, None);
            let kept = KeptTournament {
                tournament,
                region,
                logo,
            };
            (id, kept)
        });
        save.tournaments = kept.collect();
    }
    career
}

/// Plays until this day.
pub(crate) fn play_until(career: &Career, day: &str) {
    // The user doesn't answer anyone.
    let left: Vec<u32> = (1..1000).collect();
    for _ in 0..2000 {
        if career.today().as_str() >= day {
            return;
        }
        go_on(career, &left).unwrap();
        play_match(career).unwrap();
    }
    panic!("it stopped on {}", career.today());
}

/// Nobody has played it yet.
fn know(save: &mut OneTeam, one: &DueMatch) {
    split_of(save, &one.id).push(KeptMatch {
        stage: one.id.stage.clone(),
        number: one.id.number,
        game: one.game.clone(),
        score: None,
    });
    save.due.push(one.clone());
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
