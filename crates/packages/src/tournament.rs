// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reads a tournament part by part, so each problem points at its own stage.

use std::collections::BTreeMap;

use app::{Problem, Reason, Svg};
use domain::{
    Bracket, BracketMatch, Entrants, Key, Keyed, NotKeyed, Places, Play, RoundRobin, Side, Split,
    Stage, Stages, TeamList, Tournament, Weekday, Weekdays,
};

use crate::checked::{Checked, Pairs};
use crate::convert;
use crate::picture::Pictures;
use crate::piece::Piece;
use crate::raw::{Things, tournament as written};

/// A tournament, and its logo if it has one.
pub(crate) fn read(
    piece: Piece<'_>,
    pictures: &Pictures,
    problems: &mut Vec<Problem>,
) -> Option<(Tournament, Option<Svg>)> {
    let written::Tournament {
        name: Checked(name),
        full_name,
        gender,
        logo,
        region,
        teams,
        splits,
    } = piece.read(problems)?;
    let logo = convert::logo(logo, pictures)
        .map_err(|reason| problems.push(piece.problem(reason)))
        .ok();
    let count = teams.len();
    let teams = teams.into_iter().map(|Checked(team)| team).collect();
    let teams = TeamList::new(teams)
        .map_err(|team| {
            let reason = Reason::Repeated(team.to_string());
            problems.extend(piece.mentions(Some("teams"), &team.to_string(), &reason));
        })
        .ok();
    let splits = keyed(piece, "splits", splits, problems, |split, problems| {
        read_split(split, count, problems)
    });
    let tournament = Tournament {
        name,
        full_name: full_name.map(|Checked(name)| name),
        genders: convert::genders(gender),
        region: region.map(|Checked(region)| region),
        teams: teams?,
        splits: splits?.0,
    };
    Some((tournament, logo?))
}

fn read_split(piece: Piece<'_>, teams: usize, problems: &mut Vec<Problem>) -> Option<Split> {
    let written::Split {
        name: Checked(name),
        stages,
    } = piece.read(problems)?;
    let (stages, pieces) = keyed(piece, "stages", stages, problems, |stage, problems| {
        let written = stage.read(problems)?;
        read_stage(written)
            .map_err(|(field, reason)| problems.push(stage.problem_in(field, reason)))
            .ok()
    })?;
    let stages = Stages::new(teams, stages).map_err(|(stage, reason)| {
        let piece = pieces.get(&stage).copied().unwrap_or(piece);
        problems.push(piece.problem(Reason::Stage(reason)));
    });
    Some(Split {
        name,
        stages: stages.ok()?,
    })
}

type Pieces<'a> = BTreeMap<Key, Piece<'a>>;

/// Reads things that are in order. Returns also where each one is.
fn keyed<'a, T>(
    whole: Piece<'a>,
    field: &str,
    Pairs(things): Things<'a>,
    problems: &mut Vec<Problem>,
    read: impl Fn(Piece<'a>, &mut Vec<Problem>) -> Option<T>,
) -> Option<(Keyed<T>, Pieces<'a>)> {
    let before = problems.len();
    let mut pieces = BTreeMap::new();
    let mut found = Vec::new();
    for (key, thing) in things {
        let key = whole.part(key);
        let piece = whole.part(thing);
        let value = read(piece, problems);
        let Some(Checked(name)) = key.read::<Checked<Key>>(problems) else {
            continue;
        };
        if pieces.insert(name.clone(), piece).is_some() {
            problems.push(key.problem(Reason::Repeated(name.to_string())));
        }
        found.extend(value.map(|value| (name, value)));
    }
    if problems.len() > before {
        return None;
    }
    Keyed::new(found)
        .map_err(|reason| problems.push(whole.problem_in(field, not_keyed(reason))))
        .ok()
        .map(|things| (things, pieces))
}

fn not_keyed(reason: NotKeyed) -> Reason {
    match reason {
        NotKeyed::Empty => Reason::Empty,
        NotKeyed::Repeated(key) => Reason::Repeated(key.to_string()),
    }
}

/// A problem names the field that has it, as `serde_path_to_error` would.
fn read_stage(stage: written::Stage) -> Result<Stage, (&'static str, Reason)> {
    Ok(match stage {
        written::Stage::RoundRobin {
            name: Checked(name),
            teams,
            starts: Checked(starts),
            days,
            matches_a_day: Checked(matches_a_day),
            times: Checked(times),
            best_of: Checked(best_of),
        } => Stage {
            name,
            entrants: entrants(teams),
            play: Play::RoundRobin(RoundRobin {
                starts,
                days: Weekdays::new(days.into_iter().map(weekday).collect())
                    .ok_or(("RoundRobin.days", Reason::BadWeekdays))?,
                matches_a_day,
                times,
                best_of,
            }),
        },
        written::Stage::Bracket {
            name: Checked(name),
            teams,
            matches: Pairs(matches),
            ranking,
        } => {
            let matches = matches
                .into_iter()
                .map(|(Checked(key), game)| (key, bracket_match(game)))
                .collect();
            Stage {
                name,
                entrants: entrants(teams),
                play: Play::Bracket(Bracket {
                    matches: Keyed::new(matches)
                        .map_err(|reason| ("Bracket.matches", not_keyed(reason)))?,
                    ranking: ranking.into_iter().map(side).collect(),
                }),
            }
        }
    })
}

fn entrants(sources: Option<Vec<written::Source>>) -> Entrants {
    sources.map_or(Entrants::Everyone, |sources| {
        Entrants::From(sources.into_iter().map(places).collect())
    })
}

fn places(source: written::Source) -> Places {
    let written::Source::Places {
        stage: Checked(stage),
        from: Checked(from),
        to: Checked(to),
    } = source;
    Places { stage, from, to }
}

fn bracket_match(game: written::BracketMatch) -> BracketMatch {
    let written::BracketMatch {
        date: Checked(date),
        best_of: Checked(best_of),
        sides: (first, second),
    } = game;
    BracketMatch {
        date,
        best_of,
        sides: (side(first), side(second)),
    }
}

fn side(written: written::Side) -> Side {
    match written {
        written::Side::Seed(Checked(seed)) => Side::Seed(seed),
        written::Side::Winner(Checked(key)) => Side::Winner(key),
        written::Side::Loser(Checked(key)) => Side::Loser(key),
    }
}

const fn weekday(day: written::Weekday) -> Weekday {
    match day {
        written::Weekday::Monday => Weekday::Monday,
        written::Weekday::Tuesday => Weekday::Tuesday,
        written::Weekday::Wednesday => Weekday::Wednesday,
        written::Weekday::Thursday => Weekday::Thursday,
        written::Weekday::Friday => Weekday::Friday,
        written::Weekday::Saturday => Weekday::Saturday,
        written::Weekday::Sunday => Weekday::Sunday,
    }
}
