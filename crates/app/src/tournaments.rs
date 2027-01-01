// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{Date, Key, Play, Split, Stage, Tournament, TournamentId};
use serde::Serialize;
use specta::Type;

use crate::{BrokenSave, KeptTournament, Now, Save, Svg};

/// What every mention of a tournament needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct TournamentSummary {
    /// Its id, such as `tournament:cbloko`.
    pub id: String,
    /// What people call it.
    pub name: String,
    /// What the name stands for, if it is short for something.
    pub full_name: Option<String>,
    /// Its logo, as the text of an SVG picture. Not every tournament has one.
    pub logo: Option<String>,
}

/// One tournament in the list of all of them.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct TournamentLine {
    /// The tournament.
    pub tournament: TournamentSummary,
    /// The name of its region. An international event has none.
    pub region: Option<String>,
    /// How many teams it has.
    pub teams: u32,
    /// Whether the user's team plays in it.
    pub is_yours: bool,
    /// What happens in it today.
    pub now: Moment,
    /// The split in progress, or the next one.
    pub split: SplitSummary,
}

/// A part of a tournament's year.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct SplitSummary {
    /// Its key, such as `cup`.
    pub key: String,
    /// What people call it.
    pub name: String,
    /// Its first day, such as `2027-01-16`.
    pub starts: String,
    /// Its last day.
    pub ends: String,
}

/// What happens in a tournament on one day.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Moment {
    /// The next split hasn't started.
    Starts {
        /// Its first day.
        day: String,
    },
    /// Teams play a round robin today.
    MatchDay {
        /// Which match day it is, from 1.
        number: u32,
    },
    /// A stage is in progress or comes next.
    Stage {
        /// What people call it.
        name: String,
    },
    /// The season is over.
    Over,
}

impl TournamentSummary {
    pub(crate) fn new(id: &TournamentId, tournament: &Tournament, logo: Option<Svg>) -> Self {
        Self {
            id: id.to_string(),
            name: tournament.name.to_string(),
            full_name: tournament.full_name.as_ref().map(ToString::to_string),
            logo: logo.map(|Svg(text)| text),
        }
    }
}

impl SplitSummary {
    pub(crate) fn new(key: &Key, split: &Split) -> Option<Self> {
        let (starts, ends) = days(split)?;
        Some(Self {
            key: key.to_string(),
            name: split.name.to_string(),
            starts: starts.to_string(),
            ends: ends.to_string(),
        })
    }
}

/// Shows every tournament of the career, in the order of their ids.
///
/// # Errors
///
/// Returns an error if the save is damaged.
pub fn tournaments(save: &mut impl Save) -> Result<Vec<TournamentLine>, BrokenSave> {
    let now = save.now()?;
    let tournaments = save.tournaments()?;
    let lines = tournaments
        .into_iter()
        .filter_map(|(id, kept)| line(&id, kept, &now));
    Ok(lines.collect())
}

fn line(id: &TournamentId, kept: KeptTournament, now: &Now) -> Option<TournamentLine> {
    let KeptTournament {
        tournament,
        region,
        logo,
    } = kept;
    let (key, split) = split_on(&tournament, now.today)?;
    let teams = tournament.teams.as_slice();
    Some(TournamentLine {
        region: region.map(|region| region.name.to_string()),
        teams: number(teams.len()),
        is_yours: teams.contains(&now.team),
        now: moment(split, now.today)?,
        split: SplitSummary::new(key, split)?,
        tournament: TournamentSummary::new(id, &tournament, logo),
    })
}

/// A count is never near the limit.
pub(crate) fn number(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// The first and the last day with a match.
fn days(split: &Split) -> Option<(Date, Date)> {
    let spans = || {
        let stages = split.stages.all().iter();
        stages.filter_map(|(key, _)| split.stages.span(key))
    };
    let starts = spans().map(|span| span.starts).min()?;
    let ends = spans().map(|span| span.ends).max()?;
    Some((starts, ends))
}

/// The split in progress or the next one, or the last one after the season.
pub(crate) fn split_on(tournament: &Tournament, today: Date) -> Option<(&Key, &Split)> {
    let splits = || tournament.splits.iter();
    splits()
        .find(|(_, split)| days(split).is_some_and(|(_, ends)| ends >= today))
        .or_else(|| splits().last())
}

/// The stage in progress or the next one, or the last one after the split.
pub(crate) fn stage_on(split: &Split, today: Date) -> Option<(&Key, &Stage)> {
    let stages = || split.stages.all().iter();
    let is_left = |key| {
        split
            .stages
            .span(key)
            .is_some_and(|span| span.ends >= today)
    };
    stages()
        .find(|(key, _)| is_left(key))
        .or_else(|| stages().last())
}

fn moment(split: &Split, today: Date) -> Option<Moment> {
    let (starts, ends) = days(split)?;
    if today < starts {
        let day = starts.to_string();
        return Some(Moment::Starts { day });
    }
    if today > ends {
        return Some(Moment::Over);
    }
    let (key, stage) = stage_on(split, today)?;
    let match_day = match &stage.play {
        Play::RoundRobin(round_robin) => {
            let days = round_robin.match_days(split.stages.span(key)?.teams);
            days.iter().position(|day| day.date == today)
        }
        Play::Bracket(_) => None,
    };
    Some(match match_day {
        Some(before) => Moment::MatchDay {
            number: number(before + 1),
        },
        None => Moment::Stage {
            name: stage.name.to_string(),
        },
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use domain::{Name, Region};

    use super::{Moment, SplitSummary, TournamentLine, TournamentSummary, tournaments};
    use crate::save::fake::{Broken, OneTeam, broken};
    use crate::test_world::{content, cup};
    use crate::{KeptTournament, Svg};

    fn save(region: Option<Region>) -> OneTeam {
        let kept = KeptTournament {
            tournament: cup(["team:us", "team:strong", "team:weak"]),
            region,
            logo: Some(Svg("<svg/>".to_owned())),
        };
        let mut save = OneTeam::us(None, content([]));
        save.tournaments = BTreeMap::from([("tournament:cup".parse().unwrap(), kept)]);
        save
    }

    #[test]
    fn a_line_says_what_a_tournament_is() {
        let brazil = Region {
            name: Name::new("Brazil").unwrap(),
        };
        let lines = tournaments(&mut save(Some(brazil)).on("2027-01-17")).unwrap();
        let expected = TournamentLine {
            tournament: TournamentSummary {
                id: "tournament:cup".to_owned(),
                name: "Cup".to_owned(),
                full_name: None,
                logo: Some("<svg/>".to_owned()),
            },
            region: Some("Brazil".to_owned()),
            teams: 3,
            is_yours: true,
            now: Moment::Stage {
                name: "All".to_owned(),
            },
            split: SplitSummary {
                key: "one".to_owned(),
                name: "One".to_owned(),
                starts: "2027-01-16".to_owned(),
                ends: "2027-03-20".to_owned(),
            },
        };
        assert_eq!(lines, [expected]);
    }

    #[test]
    fn a_line_says_what_happens_today() {
        let stage = |name: &str| Moment::Stage {
            name: name.to_owned(),
        };
        let starts = |day: &str| Moment::Starts {
            day: day.to_owned(),
        };
        for (today, split, now) in [
            ("2027-01-15", "one", starts("2027-01-16")),
            ("2027-01-16", "one", Moment::MatchDay { number: 1 }),
            ("2027-01-29", "one", stage("All")),
            ("2027-01-30", "one", Moment::MatchDay { number: 3 }),
            ("2027-01-31", "one", stage("Best")),
            ("2027-03-20", "one", stage("Final")),
            ("2027-03-21", "two", starts("2027-07-17")),
            ("2027-09-18", "two", stage("Final")),
            ("2027-09-19", "two", Moment::Over),
        ] {
            let lines = tournaments(&mut save(None).on(today)).unwrap();
            assert_eq!(lines[0].now, now, "{today}");
            assert_eq!(lines[0].split.key, split, "{today}");
        }
    }

    #[test]
    fn a_damaged_save_has_no_tournaments() {
        assert_eq!(tournaments(&mut Broken), Err(broken()));
    }
}
