// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks what the tournaments of a world have to do with each other.

use std::collections::BTreeSet;

use app::{Problem, Reason, Svg};
use domain::{BadLink, Key, Links, Seasons, StartDates, Tournament, TournamentId, TournamentKind};

use crate::piece::Piece;
use crate::reader::{Entries, Entry};
use crate::tournament::stage_in;

/// Every tournament that this one takes teams from, now or for the next season.
pub(crate) fn others(tournament: &Tournament) -> impl Iterator<Item = &TournamentId> {
    let next = tournament.next_season.iter().flatten();
    let all = tournament.outside().chain(next.map(|places| &places.of));
    let all: BTreeSet<&TournamentId> = all.map(|part| &part.tournament).collect();
    all.into_iter()
}

/// Reports lists of teams that can't be, and then stages that aren't in the
/// season. All tournaments of the world have to be here.
pub(crate) fn check(
    tournaments: &Entries<'_, TournamentKind, (Tournament, Option<Svg>)>,
    start: Option<StartDates>,
) -> Vec<Problem> {
    let all = tournaments.iter().map(|(id, entry)| (id, &entry.value.0));
    let links = Links::new(all);
    let mut problems = Vec::new();
    for (id, Entry { value, piece }) in tournaments {
        for BadLink { stage, reason } in links.check(id) {
            let reason = Reason::Stage(reason);
            problems.push(match stage {
                Some((split, stage)) => at(*piece, &split, &stage, reason),
                None => piece.problem_in("next_season", reason),
            });
        }
        if let Some(start) = start {
            problems.extend(outside(&value.0, *piece, start));
        }
    }
    problems
}

/// A problem with every stage that has a match before or after the season.
fn outside(tournament: &Tournament, piece: Piece<'_>, start: StartDates) -> Vec<Problem> {
    let (first, last) = Seasons::new(start.season()).first_days();
    let splits = tournament.splits.iter();
    let stages = splits.flat_map(|(split, one)| {
        let stages = one.stages.all().iter();
        stages.filter_map(move |(stage, _)| Some((split, stage, one.stages.span(stage)?)))
    });
    let outside = stages.filter(|(_, _, span)| span.starts < first || span.ends > last);
    outside
        .map(|(split, stage, _)| at(piece, split, stage, Reason::OutsideSeason { first, last }))
        .collect()
}

fn at(piece: Piece<'_>, split: &Key, stage: &Key, reason: Reason) -> Problem {
    stage_in(piece, split, stage)
        .unwrap_or(piece)
        .problem(reason)
}
