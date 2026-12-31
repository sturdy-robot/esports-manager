// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{Coach, Country, Name};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::picture::is_picture;
use crate::{NoWorld, NotSaved, Now, World};

/// What the user chose in New Game.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
pub struct Choices {
    /// The coach's name, as the user typed it.
    pub name: String,
    /// How people refer to the coach.
    pub pronouns: Pronouns,
    /// The coach's country, such as `BR`.
    pub country: String,
    /// The id of the coach's picture.
    pub picture: String,
    /// The id of the coach's background.
    pub background: String,
    /// The id of the team.
    pub team: String,
    /// When the career begins.
    pub start: Start,
}

/// How people refer to the coach.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum Pronouns {
    /// "She" in English and "ela" in Portuguese.
    She,
    /// "He" in English and "ele" in Portuguese.
    He,
    /// "They" in English. Other languages avoid words with a gender where they can.
    They,
}

impl From<Pronouns> for domain::Pronouns {
    fn from(pronouns: Pronouns) -> Self {
        match pronouns {
            Pronouns::She => Self::She,
            Pronouns::He => Self::He,
            Pronouns::They => Self::They,
        }
    }
}

/// When a career begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum Start {
    /// Just before the first match.
    Season,
    /// When the transfer window opens.
    Roster,
}

/// Why a career didn't start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum NotStarted {
    /// The name is empty or too long.
    BadName,
    /// The world can't be read any more.
    NoWorld,
    /// The world doesn't have one of the choices. The page never offers one.
    NotOffered,
    /// The disk has no space left.
    Full,
    /// The save couldn't be written for another reason.
    Refused,
}

impl From<NoWorld> for NotStarted {
    fn from(_: NoWorld) -> Self {
        Self::NoWorld
    }
}

impl From<NotSaved> for NotStarted {
    fn from(reason: NotSaved) -> Self {
        match reason {
            NotSaved::Full => Self::Full,
            NotSaved::Refused => Self::Refused,
        }
    }
}

/// Where the careers are kept, such as a folder.
pub trait Careers {
    /// Keeps a new career, and makes it the one in progress.
    ///
    /// # Errors
    ///
    /// Returns the reason if nothing was kept.
    fn begin(&self, world: &World, coach: &Coach, now: &Now) -> Result<(), NotSaved>;
}

/// Starts a career.
///
/// # Errors
///
/// Returns the reason if there is no new career.
pub fn start(world: &World, choices: &Choices, careers: &impl Careers) -> Result<(), NotStarted> {
    let name = Name::new(choices.name.trim()).ok_or(NotStarted::BadName)?;
    let (coach, now) = chosen(world, choices, name).ok_or(NotStarted::NotOffered)?;
    Ok(careers.begin(world, &coach, &now)?)
}

fn chosen(world: &World, choices: &Choices, name: Name) -> Option<(Coach, Now)> {
    let Choices {
        name: _,
        pronouns,
        country,
        picture,
        background,
        team,
        start,
    } = choices;
    let coach = Coach {
        name,
        pronouns: (*pronouns).into(),
        country: Country::new(country)?,
        picture: picture.parse().ok()?,
        background: background.parse().ok()?,
    };
    let now = Now {
        today: match start {
            Start::Season => world.start.season(),
            Start::Roster => world.start.roster(),
        },
        team: team.parse().ok()?,
    };
    let is_offered = is_picture(picture)
        && world.backgrounds.contains_key(&coach.background)
        && world.teams.contains_key(&now.team);
    is_offered.then_some((coach, now))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use domain::Coach;

    use super::{Careers, Choices, NotStarted, Pronouns, Start, start};
    use crate::test_world::world;
    use crate::{NotSaved, Now, World};

    struct Kept {
        result: Result<(), NotSaved>,
        careers: RefCell<Vec<(Coach, Now)>>,
    }

    impl Careers for Kept {
        fn begin(&self, _: &World, coach: &Coach, now: &Now) -> Result<(), NotSaved> {
            self.careers.borrow_mut().push((coach.clone(), now.clone()));
            self.result
        }
    }

    fn kept(result: Result<(), NotSaved>) -> Kept {
        Kept {
            result,
            careers: RefCell::default(),
        }
    }

    fn choices() -> Choices {
        Choices {
            name: " Rafa Moraes ".to_owned(),
            pronouns: Pronouns::They,
            country: "BR".to_owned(),
            picture: "picture:silhouette_1".to_owned(),
            background: "background:analyst".to_owned(),
            team: "team:strong".to_owned(),
            start: Start::Season,
        }
    }

    // spec: GAME-004
    #[test]
    fn a_career_starts_on_the_day_that_the_user_chose() {
        for (when, day) in [(Start::Season, "2027-01-04"), (Start::Roster, "2026-11-16")] {
            let careers = kept(Ok(()));
            let choices = Choices {
                start: when,
                ..choices()
            };
            assert_eq!(start(&world(), &choices, &careers), Ok(()));
            let careers = careers.careers.into_inner();
            let [(coach, now)] = &careers[..] else {
                panic!("one career");
            };
            assert_eq!(now.today.to_string(), day);
            assert_eq!(now.team.to_string(), "team:strong");
            assert_eq!(coach.name.to_string(), "Rafa Moraes");
            assert_eq!(coach.country.as_str(), "BR");
            assert_eq!(coach.picture.to_string(), "picture:silhouette_1");
            assert_eq!(coach.background.to_string(), "background:analyst");
        }
    }

    // spec: GAME-015
    #[test]
    fn the_coach_keeps_the_pronouns_that_the_user_chose() {
        for (chosen, kept_as) in [
            (Pronouns::She, domain::Pronouns::She),
            (Pronouns::He, domain::Pronouns::He),
            (Pronouns::They, domain::Pronouns::They),
        ] {
            let careers = kept(Ok(()));
            let choices = Choices {
                pronouns: chosen,
                ..choices()
            };
            assert_eq!(start(&world(), &choices, &careers), Ok(()));
            let coaches = careers.careers.into_inner();
            assert_eq!(coaches[0].0.pronouns, kept_as);
        }
    }

    #[test]
    fn a_choice_that_can_not_be_starts_nothing() {
        let wrong = |change: fn(&mut Choices)| {
            let careers = kept(Ok(()));
            let mut choices = choices();
            change(&mut choices);
            let result = start(&world(), &choices, &careers);
            assert_eq!(careers.careers.into_inner(), []);
            result
        };
        assert_eq!(
            wrong(|new| new.name = "  ".to_owned()),
            Err(NotStarted::BadName)
        );
        assert_eq!(
            wrong(|new| new.name = "a".repeat(41)),
            Err(NotStarted::BadName)
        );
        for change in [
            |new: &mut Choices| new.country = "Brazil".to_owned(),
            |new: &mut Choices| new.picture = "picture:me".to_owned(),
            |new: &mut Choices| new.background = "background:king".to_owned(),
            |new: &mut Choices| new.team = "team:nobody".to_owned(),
        ] {
            assert_eq!(wrong(change), Err(NotStarted::NotOffered));
        }
    }

    #[test]
    fn a_career_that_can_not_be_kept_says_why() {
        for (reason, expected) in [
            (NotSaved::Full, NotStarted::Full),
            (NotSaved::Refused, NotStarted::Refused),
        ] {
            let result = start(&world(), &choices(), &kept(Err(reason)));
            assert_eq!(result, Err(expected));
        }
    }
}
