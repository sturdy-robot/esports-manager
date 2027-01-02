// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{BracketPart, Placed};
use serde::Serialize;
use specta::Type;

use super::Stage;
use crate::tournaments::number;

/// Something worth knowing about how a bracket works.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BracketFact {
    /// It gives places in a later stage.
    GivesPlaces {
        /// How many.
        count: u32,
        /// What people call that stage.
        stage: String,
    },
    /// These places can lose a match and go on.
    SecondChance {
        /// The best of them, from 1.
        first: u32,
        /// The worst of them.
        last: u32,
    },
    /// These places go out with their first defeat, and need several wins.
    MustWin {
        /// The best of them, from 1.
        first: u32,
        /// The worst of them.
        last: u32,
        /// How many wins they need.
        times: u32,
    },
    /// Everyone can lose once.
    TwoLosses,
    /// Nobody can lose.
    OneLoss,
    /// The best teams don't play the first round.
    Skips {
        /// How many of them.
        count: u32,
        /// The stage in which they were the best.
        stage: String,
    },
}

impl Stage<'_> {
    /// What is worth knowing about how the bracket works.
    pub(super) fn facts(&self, placed: &[Placed<'_>]) -> Vec<BracketFact> {
        let has = |part| placed.iter().any(|one| one.part == part);
        if has(BracketPart::Single) {
            return self.play_in_facts();
        }
        let losses = if has(BracketPart::Lower) {
            BracketFact::TwoLosses
        } else {
            BracketFact::OneLoss
        };
        [losses].into_iter().chain(self.skips(placed)).collect()
    }

    fn play_in_facts(&self) -> Vec<BracketFact> {
        let gives = self.leads_to(1).map(|stage| BracketFact::GivesPlaces {
            count: number(self.stages.go_on(self.key)),
            stage,
        });
        let ways: Vec<(u32, usize, bool)> = (1..)
            .map_while(|seed| {
                let way = self.bracket.way(seed)?;
                Some((self.place(seed), way.wins, way.has_second_chance))
            })
            .collect();
        let same = ways.chunk_by(|one, other| (one.1, one.2) == (other.1, other.2));
        let fact = |group: &[(u32, usize, bool)]| {
            let (&(first, wins, has_second_chance), &(last, ..)) = (group.first()?, group.last()?);
            if has_second_chance {
                return Some(BracketFact::SecondChance { first, last });
            }
            (wins > 1).then(|| BracketFact::MustWin {
                first,
                last,
                times: number(wins),
            })
        };
        gives.into_iter().chain(same.filter_map(fact)).collect()
    }

    /// The best teams of the stage before, if they wait for the first round.
    fn skips(&self, placed: &[Placed<'_>]) -> Option<BracketFact> {
        let waits = |seed: &usize| {
            let first = self.bracket.way(*seed).map(|way| way.first);
            placed
                .iter()
                .any(|one| Some(one.key) == first && one.column > 1)
        };
        let most = 2 * placed.len();
        let count = (1..=most).take_while(waits).count();
        let (stage, place) = self.stages.source(self.key, count)?;
        // Otherwise they come from several stages, and were not the best of one.
        (place == count).then(|| BracketFact::Skips {
            count: number(count),
            stage: self.name_of(stage),
        })
    }
}
