// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Time moves forward, one day after the other.

use domain::Weekday;

use crate::feelings::Feelings;
use crate::results::{play_all, plays_on};
use crate::{BrokenSave, NotMoved, Now, Save, Step, Timeline};

/// Time stops after this many days even if nothing needs the user, so it can
/// never run forever.
const MOST_DAYS: u32 = 365;

/// Moves time forward to the next thing that needs the user. It does nothing
/// while their team still has to play today.
///
/// # Errors
///
/// Returns the reason if time stopped before that.
pub fn go_on(career: &impl Timeline) -> Result<(), NotMoved> {
    let mut days = 0;
    let mut before = None;
    career.advance(&mut |save| {
        let today = save.now()?.today;
        // A day that wasn't kept would come again and again.
        if before.replace(today) == Some(today) {
            return Ok(None);
        }
        let has_moved = days > 0;
        if has_moved && (days == MOST_DAYS || needs_user(save)?) {
            return Ok(None);
        }
        days += 1;
        next_day(save)
    })
}

/// Plays today's match of the user's team, and the other matches of the day.
/// Without one, or if it is over, this does nothing.
///
/// # Errors
///
/// Returns the reason if the match wasn't played.
pub fn play_match(career: &impl Timeline) -> Result<(), NotMoved> {
    let mut has_played = false;
    career.advance(&mut |save| {
        let Now { today, team } = save.now()?;
        if has_played || !plays_on(save, &team, today)? {
            return Ok(None);
        }
        has_played = true;
        let mut feelings = Feelings::read(save)?;
        let results = play_all(save, today, &mut feelings)?;
        Ok(Some(Step {
            today,
            results,
            morale: feelings.changed(),
        }))
    })
}

/// Ends the day. Its matches are played, unless the user's is among them.
fn next_day(save: &mut dyn Save) -> Result<Option<Step>, BrokenSave> {
    let Now { today, team } = save.now()?;
    if plays_on(save, &team, today)? {
        return Ok(None);
    }
    // The calendar ends with the year 9999.
    let Ok(tomorrow) = today.tomorrow() else {
        return Ok(None);
    };
    let mut feelings = Feelings::read(save)?;
    let results = play_all(save, today, &mut feelings)?;
    feelings.sleep();
    Ok(Some(Step {
        today: tomorrow,
        results,
        morale: feelings.changed(),
    }))
}

/// Whether time stops today. When the team has no match ahead, it stops every
/// Monday, so that it always stops.
fn needs_user(save: &mut dyn Save) -> Result<bool, BrokenSave> {
    let Now { today, team } = save.now()?;
    Ok(match save.next_match_day(&team)? {
        Some(day) => day <= today,
        None => today.weekday() == Weekday::Monday,
    })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use domain::{BestOf, Match, Morale};

    use super::{go_on, play_match};
    use crate::save::fake::OneTeam;
    use crate::test_world::{content, key, player, world};
    use crate::{DueMatch, MatchId, NotMoved, NotSaved, Plan, Step, Timeline};

    struct Career {
        save: RefCell<OneTeam>,
        steps: RefCell<Vec<Step>>,
        /// The disk is full after this many steps.
        space: usize,
        /// Says that it keeps each step, and doesn't.
        forgets: bool,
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
            let is_over = |due: &DueMatch| step.results.iter().any(|(id, _)| *id == due.id);
            save.due.retain(|due| !is_over(due));
            save.morale.extend(step.morale.clone());
            self.steps.borrow_mut().push(step);
            Ok(())
        }
    }

    /// A match is written as `2027-02-13 us them`. It starts on a Wednesday.
    fn career(matches: &[&str]) -> Career {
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

    fn id(tournament: &str, number: u16) -> MatchId {
        MatchId {
            tournament: format!("tournament:{tournament}").parse().unwrap(),
            split: key("one"),
            stage: key("all"),
            season: 1,
            number,
        }
    }

    impl Career {
        fn today(&self) -> String {
            self.save.borrow().now.today.to_string()
        }

        /// The day after each step, and the numbers of the matches in it.
        fn days(&self) -> Vec<(String, Vec<u16>)> {
            let day = |step: &Step| {
                let played = step.results.iter().map(|(id, _)| id.number);
                (step.today.to_string(), played.collect())
            };
            self.steps.borrow().iter().map(day).collect()
        }
    }

    // spec: LOOP-001
    #[test]
    fn continue_stops_on_the_day_of_the_next_match() {
        let career = career(&["2027-02-12 us weak"]);
        go_on(&career).unwrap();
        let days = [("2027-02-11", vec![]), ("2027-02-12", vec![])];
        assert_eq!(career.days(), days.map(|(day, all)| (day.to_owned(), all)));
    }

    #[test]
    fn continue_waits_until_the_match_is_played() {
        let career = career(&["2027-02-10 weak us", "2027-02-14 us weak"]);
        go_on(&career).unwrap();
        assert_eq!(career.days(), []);
        play_match(&career).unwrap();
        assert_eq!(career.today(), "2027-02-10");
        go_on(&career).unwrap();
        assert_eq!(career.today(), "2027-02-14");
    }

    // spec: COMP-003
    #[test]
    fn a_match_of_other_teams_is_played_without_a_stop() {
        let career = career(&[
            "2027-02-10 weak strong",
            "2027-02-11 strong empty",
            "2027-02-12 us weak",
            "2027-02-12 strong empty",
        ]);
        go_on(&career).unwrap();
        let days = [("2027-02-11", vec![1]), ("2027-02-12", vec![2])];
        assert_eq!(career.days(), days.map(|(day, all)| (day.to_owned(), all)));
    }

    #[test]
    fn a_match_day_ends_with_every_result_and_only_once() {
        let career = career(&["2027-02-10 weak strong", "2027-02-10 us weak"]);
        play_match(&career).unwrap();
        play_match(&career).unwrap();
        assert_eq!(career.days(), [("2027-02-10".to_owned(), vec![1, 2])]);
    }

    #[test]
    fn without_a_match_today_there_is_nothing_to_play() {
        let career = career(&["2027-02-10 weak strong", "2027-02-12 us weak"]);
        play_match(&career).unwrap();
        assert_eq!(career.days(), []);
    }

    #[test]
    fn without_a_match_ahead_time_stops_every_monday() {
        let career = career(&["2027-02-16 weak strong"]);
        go_on(&career).unwrap();
        assert_eq!(career.today(), "2027-02-15");
        go_on(&career).unwrap();
        assert_eq!(career.today(), "2027-02-22");
    }

    #[test]
    fn time_never_runs_for_more_than_a_year() {
        let career = Career {
            space: 1000,
            ..career(&["2029-02-10 us weak"])
        };
        go_on(&career).unwrap();
        assert_eq!(career.today(), "2028-02-10");
    }

    #[test]
    fn a_step_that_is_not_kept_never_comes_again() {
        let career = Career {
            forgets: true,
            ..career(&["2027-02-12 us weak"])
        };
        go_on(&career).unwrap();
        assert_eq!(career.days().len(), 1);
        career.save.borrow_mut().now.today = "2027-02-12".parse().unwrap();
        play_match(&career).unwrap();
        assert_eq!(career.days().len(), 2);
    }

    #[test]
    fn the_last_day_of_the_calendar_has_no_next_one() {
        let career = career(&[]);
        let save = career.save.replace(OneTeam::us(None, content([])));
        career.save.replace(save.on("9999-12-31"));
        go_on(&career).unwrap();
        assert_eq!(career.days(), []);
    }

    #[test]
    fn a_problem_stops_time_and_keeps_the_days_before() {
        let career = Career {
            space: 1,
            ..career(&["2027-02-14 us weak"])
        };
        assert_eq!(go_on(&career), Err(NotMoved::Full));
        assert_eq!(career.today(), "2027-02-11");
    }

    /// Who won each of 50 matches, with matches of these tournaments on one day.
    fn winners(tournaments: &[&str], seed: u64) -> Vec<bool> {
        let career = career(&["2027-02-10 us weak"]);
        {
            let mut save = career.save.borrow_mut();
            save.seed = seed;
            let game = save.due[0].game.clone();
            save.due = tournaments
                .iter()
                .flat_map(|name| (1..=50).map(|number| id(name, number)))
                .map(|id| DueMatch {
                    id,
                    game: game.clone(),
                })
                .collect();
        }
        play_match(&career).unwrap();
        let steps = career.steps.borrow();
        let cup = "tournament:cup".parse().unwrap();
        let results = steps[0].results.iter();
        results
            .filter(|(id, _)| id.tournament == cup)
            .map(|(_, score)| score.games().0 == 2)
            .collect()
    }

    // spec: COMP-014
    #[test]
    fn a_match_has_its_own_result_in_each_save() {
        let first = winners(&["cup"], 7);
        assert_eq!(winners(&["a_mod", "cup"], 7), first);
        assert_ne!(winners(&["cup"], 8), first);
        let won = first.iter().filter(|won| **won).count();
        assert!((40..50).contains(&won), "{won}");
    }

    /// The morale of Ana and Bia after each step that changed it.
    fn morale(career: &Career) -> Vec<Vec<u8>> {
        let steps = career.steps.borrow();
        let changed = steps.iter().map(|step| step.morale.values());
        changed
            .map(|all| all.map(|morale| u8::from(*morale)).collect())
            .collect()
    }

    #[test]
    fn a_result_changes_how_both_teams_feel() {
        let career = career(&["2027-02-10 us weak", "2027-02-13 us weak"]);
        play_match(&career).unwrap();
        // Ana's team is 10 OVR better, and wins this one.
        assert_eq!(morale(&career), [[53, 47]]);
        go_on(&career).unwrap();
        assert_eq!(
            morale(&career)[1..],
            [vec![52, 48], vec![51, 49], vec![50, 50]]
        );
    }

    #[test]
    fn a_match_between_other_teams_changes_their_morale_overnight() {
        let career = career(&["2027-02-10 weak strong", "2027-02-11 us weak"]);
        go_on(&career).unwrap();
        // Both teams have the same players here, and nobody else changes.
        assert_eq!(morale(&career).len(), 1);
    }

    // spec: PLYR-019
    #[test]
    fn a_match_uses_the_morale_of_its_day() {
        let wins = |ana: i64| {
            let career = career(&["2027-02-10 us weak"]);
            {
                let mut save = career.save.borrow_mut();
                let ana = ("player:ana".parse().unwrap(), Morale::new(ana).unwrap());
                save.morale.extend([ana]);
                let game = save.due[0].game.clone();
                save.due = (1..=400)
                    .map(|number| DueMatch {
                        id: id("cup", number),
                        game: game.clone(),
                    })
                    .collect();
            }
            play_match(&career).unwrap();
            let steps = career.steps.borrow();
            let results = steps[0].results.iter();
            results.filter(|(_, score)| score.games().0 == 2).count()
        };
        assert!(wins(0) < wins(50) && wins(50) < wins(100));
    }
}
