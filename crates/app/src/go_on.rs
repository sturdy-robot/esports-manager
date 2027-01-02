// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Time moves forward, one day after the other.

use domain::{Date, Weekday};

use crate::calendar::next_season;
use crate::draw::plays;
use crate::feelings::Feelings;
use crate::newsroom;
use crate::results::{DayOfMatches, play_day, plays_on};
use crate::talks::{last_chances, leave_unanswered, someone_waits, who_asks};
use crate::taunts;
use crate::{BrokenSave, NotMoved, Now, Save, Step, Timeline};

/// Time stops after this many days even if nothing needs the user, so it can
/// never run forever.
const MOST_DAYS: u32 = 365;

/// Moves time forward to the next thing that needs the user. It does nothing
/// while their team still has to play today, or while a player waits for an
/// answer until tonight. `left` has the numbers of the talks that the user
/// leaves unanswered.
///
/// # Errors
///
/// Returns the reason if time stopped before that.
pub fn go_on(career: &impl Timeline, left: &[u32]) -> Result<(), NotMoved> {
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
        let waits = last_chances(save, today)?;
        if !waits.iter().all(|kept| left.contains(&kept.number)) {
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
        let day = play_day(save, today, &team, &mut feelings)?;
        Ok(Some(after_matches(save, today, day, feelings)?))
    })
}

/// What changes when matches are over and the day goes on.
fn after_matches(
    save: &mut dyn Save,
    today: Date,
    DayOfMatches { results, new }: DayOfMatches,
    feelings: Feelings,
) -> Result<Step, BrokenSave> {
    Ok(Step {
        articles: newsroom::about_matches(save, today, &results, &new)?,
        new_matches: new,
        results: results.into_iter().map(Into::into).collect(),
        ..feelings.step(today)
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
    let day = play_day(save, today, &team, &mut feelings)?;
    // A tie that their own game decides. The day goes on until it is played.
    if plays(&day.new, &team, today) {
        return Ok(Some(after_matches(save, today, day, feelings)?));
    }
    let DayOfMatches { results, mut new } = day;
    let endings = leave_unanswered(save, today, &mut feelings)?;
    let mut articles = newsroom::at_night(save, today, &results, &new)?;
    articles.extend(taunts::at_night(save, today, &results, &mut feelings)?);
    feelings.sleep(tomorrow);
    let seasons = save.seasons()?;
    let new_season = if seasons.on(tomorrow) > seasons.on(today) {
        let (season, known) = next_season(save, &results)?;
        new.extend(known);
        Some(season)
    } else {
        None
    };
    Ok(Some(Step {
        articles,
        new_season,
        new_matches: new,
        results: results.into_iter().map(Into::into).collect(),
        asked: who_asks(save, today, tomorrow)?,
        endings,
        ..feelings.step(tomorrow)
    }))
}

/// Whether time stops today. When the team has no match ahead, it stops every
/// Monday, so that it always stops.
fn needs_user(save: &mut dyn Save) -> Result<bool, BrokenSave> {
    let Now { today, team } = save.now()?;
    if someone_waits(save, today)? {
        return Ok(true);
    }
    Ok(match save.next_match_day(&team)? {
        Some(day) => day <= today,
        None => today.weekday() == Weekday::Monday,
    })
}

#[cfg(test)]
mod tests {
    use domain::Morale;

    use super::{go_on, play_match};
    use crate::save::fake::OneTeam;
    use crate::test_world::career::{Career, career, id};
    use crate::test_world::content;
    use crate::{DueMatch, GameRecords, NotMoved, Save};

    // spec: LOOP-001
    #[test]
    fn continue_stops_on_the_day_of_the_next_match() {
        let career = career(&["2027-02-12 us weak"]);
        go_on(&career, &[]).unwrap();
        let days = [("2027-02-11", vec![]), ("2027-02-12", vec![])];
        assert_eq!(career.days(), days.map(|(day, all)| (day.to_owned(), all)));
    }

    #[test]
    fn continue_waits_until_the_match_is_played() {
        let career = career(&["2027-02-10 weak us", "2027-02-14 us weak"]);
        go_on(&career, &[]).unwrap();
        assert_eq!(career.days(), []);
        play_match(&career).unwrap();
        assert_eq!(career.today(), "2027-02-10");
        go_on(&career, &[]).unwrap();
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
        go_on(&career, &[]).unwrap();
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
        go_on(&career, &[]).unwrap();
        assert_eq!(career.today(), "2027-02-15");
        go_on(&career, &[]).unwrap();
        assert_eq!(career.today(), "2027-02-22");
    }

    #[test]
    fn time_never_runs_for_more_than_a_year() {
        let career = Career {
            space: 1000,
            ..career(&["2029-02-10 us weak"])
        };
        go_on(&career, &[]).unwrap();
        assert_eq!(career.today(), "2028-02-10");
    }

    #[test]
    fn a_step_that_is_not_kept_never_comes_again() {
        let career = Career {
            forgets: true,
            ..career(&["2027-02-12 us weak"])
        };
        go_on(&career, &[]).unwrap();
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
        go_on(&career, &[]).unwrap();
        assert_eq!(career.days(), []);
    }

    #[test]
    fn a_problem_stops_time_and_keeps_the_days_before() {
        let career = Career {
            space: 1,
            ..career(&["2027-02-14 us weak"])
        };
        assert_eq!(go_on(&career, &[]), Err(NotMoved::Full));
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
            .filter(|one| one.id.tournament == cup)
            .map(|one| one.score.games().0 == 2)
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

    // spec: MTCH-011
    #[test]
    fn each_game_of_a_match_has_its_record() {
        let career = career(&["2027-02-10 us weak"]);
        play_match(&career).unwrap();
        let steps = career.steps.borrow();
        let one = &steps[0].results[0];
        let GameRecords::Moba(games) = &one.games;
        let won = games.iter().filter(|game| game.has_first_won).count();
        let lost = games.len() - won;
        let (first, second) = one.score.games();
        assert_eq!((won, lost), (first.into(), second.into()));
        let players = &games[0].teams.0.players;
        assert_eq!(players[0].player.to_string(), "player:ana");
        let mut save = career.save.borrow_mut();
        assert_eq!(Save::games(&mut *save, &one.id).unwrap(), one.games);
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
        assert_eq!(morale(&career), [[53, 46]]);
        go_on(&career, &[]).unwrap();
        assert_eq!(morale(&career)[1..], [[52, 47], [51, 48], [50, 49]]);
    }

    #[test]
    fn a_match_between_other_teams_changes_their_morale_overnight() {
        let career = career(&["2027-02-10 weak strong", "2027-02-11 us weak"]);
        go_on(&career, &[]).unwrap();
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
            results.filter(|one| one.score.games().0 == 2).count()
        };
        assert!(wins(0) < wins(50) && wins(50) < wins(100));
    }
}
