// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a bracket looks like.

use domain::{
    Bracket, BracketMatch, BracketPart, BracketState, Date, Key, Placed, Round, Score, Side,
    Stages, TeamId,
};
use serde::Serialize;
use specta::Type;

use crate::KeptMatch;
use crate::draw::results;
use crate::tournaments::number;

/// A bracket.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct BracketView {
    /// Its matches, in order.
    pub matches: Vec<BracketMatchView>,
    /// What is worth knowing about how it works.
    pub facts: Vec<BracketFact>,
}

/// A match of a bracket.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct BracketMatchView {
    /// What people call it.
    pub round: RoundName,
    /// Where it belongs.
    pub part: PartName,
    /// Where it stands from the start, from 1.
    pub column: u32,
    /// The day.
    pub day: String,
    /// The hour it starts, such as 13.
    pub hour: u8,
    /// How long it is.
    pub best_of: u8,
    /// The team that comes first.
    pub first: BracketSide,
    /// The other team.
    pub second: BracketSide,
    /// How many games each won, if it is over.
    pub score: Option<(u8, u8)>,
    /// What comes next for the team that wins it.
    pub winner: BracketOutcome,
    /// What comes next for the team that loses it.
    pub loser: BracketOutcome,
}

/// A team of a bracket.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct BracketSide {
    /// Its id, or nothing while nobody knows who it is.
    pub team: Option<String>,
    /// Where it comes from.
    pub from: BracketSource,
}

/// Where a team of a bracket comes from.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BracketSource {
    /// A place in an earlier stage.
    Place {
        /// What people call the stage.
        stage: String,
        /// The place, from 1.
        place: u32,
    },
    /// A place in the list of the tournament's teams.
    Seed {
        /// The place, from 1.
        number: u32,
    },
    /// Who wins a match.
    Winner {
        /// The place of that match in the list, from 0.
        of: u32,
    },
    /// Who loses a match.
    Loser {
        /// The place of that match in the list, from 0.
        of: u32,
    },
}

/// What people call a match of a bracket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RoundName {
    /// It decides the champion.
    Final,
    /// It decides the champion, after an upper and a lower bracket.
    GrandFinal,
    /// The last one of the upper bracket.
    UpperFinal,
    /// The last one of the lower bracket.
    LowerFinal,
    /// One of the last two before a final.
    Semifinal,
    /// One of the last four before the semifinals.
    Quarterfinal,
    /// The losers of the semifinals play it.
    ThirdPlace,
    /// A round before those with names.
    Number {
        /// Which one, from 1.
        number: u32,
    },
    /// A round of the lower bracket.
    Lower {
        /// Which one, from 1.
        number: u32,
    },
    /// Two places of the stage before.
    Places {
        /// The place of the first team, from 1.
        first: u32,
        /// The place of the other team.
        second: u32,
    },
    /// The last place that a play-in gives away.
    LastPlace,
}

/// Where in a bracket a match belongs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum PartName {
    /// The matches stand beside each other.
    Single,
    /// Nobody in it has lost.
    Upper,
    /// Everyone in it has lost once.
    Lower,
    /// Where both parts meet.
    Final,
}

/// What comes next for a team after a match.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BracketOutcome {
    /// It plays another match of the bracket.
    PlaysOn {
        /// The place of that match in the list, from 0.
        of: u32,
    },
    /// It has a place in a later stage.
    GoesOn {
        /// What people call that stage.
        stage: String,
    },
    /// It has won the split.
    Champion,
    /// It doesn't play again in this split.
    Out,
}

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

/// A bracket of a split, and what is known about it.
pub(crate) struct Stage<'a> {
    pub(crate) bracket: &'a Bracket,
    pub(crate) stages: &'a Stages,
    pub(crate) key: &'a Key,
    /// Its teams in seed order, once they are known.
    pub(crate) teams: Option<Vec<TeamId>>,
    /// The matches of it that the save has.
    pub(crate) matches: &'a [&'a KeptMatch],
}

/// The first match of a day starts at 13:00. They are long, so the next one
/// starts three hours later.
const FIRST_HOUR: u8 = 13;
const HOURS_APART: u8 = 3;
/// A day with many matches plays the last ones at the same time.
const LAST_HOUR: u8 = 22;

impl Stage<'_> {
    pub(crate) fn view(&self) -> BracketView {
        let placed = self.bracket.placed();
        let results = results(self.bracket, self.matches);
        let none = Vec::new();
        let state = BracketState::new(self.bracket, self.teams.as_ref().unwrap_or(&none), &results);
        let mut matches = Vec::new();
        for (index, one) in (1..).zip(&placed) {
            let kept = self.matches.iter().find(|kept| kept.number == index);
            let side = |side| BracketSide {
                team: state.team(side).map(ToString::to_string),
                from: self.source(side),
            };
            matches.push(BracketMatchView {
                round: self.round(one.round),
                part: one.part.into(),
                column: number(one.column),
                day: one.game.date.to_string(),
                hour: hour(&placed, one),
                best_of: one.game.best_of.games(),
                first: side(&one.game.sides.0),
                second: side(&one.game.sides.1),
                score: kept.and_then(|kept| kept.score).map(Score::games),
                winner: self.outcome(&Side::Winner(one.key.clone())),
                loser: self.outcome(&Side::Loser(one.key.clone())),
            });
        }
        BracketView {
            matches,
            facts: self.facts(&placed),
        }
    }

    fn source(&self, side: &Side) -> BracketSource {
        let index = |of: &Key| {
            let keys = self.bracket.matches.iter();
            number(keys.take_while(|(key, _)| *key != of).count())
        };
        match side {
            Side::Seed(seed) => match self.stages.source(self.key, seed.get()) {
                Some((stage, place)) => BracketSource::Place {
                    stage: self.name_of(stage),
                    place: number(place),
                },
                None => BracketSource::Seed {
                    number: number(seed.get()),
                },
            },
            Side::Winner(of) => BracketSource::Winner { of: index(of) },
            Side::Loser(of) => BracketSource::Loser { of: index(of) },
        }
    }

    fn name_of(&self, stage: &Key) -> String {
        let stage = self.stages.all().get(stage);
        stage.map_or_else(String::new, |stage| stage.name.to_string())
    }

    /// The place that a seed has in the stage it comes from.
    fn place(&self, seed: usize) -> u32 {
        let source = self.stages.source(self.key, seed);
        number(source.map_or(seed, |(_, place)| place))
    }

    fn round(&self, round: Round) -> RoundName {
        match round {
            Round::Final => RoundName::Final,
            Round::GrandFinal => RoundName::GrandFinal,
            Round::UpperFinal => RoundName::UpperFinal,
            Round::LowerFinal => RoundName::LowerFinal,
            Round::Semifinal => RoundName::Semifinal,
            Round::Quarterfinal => RoundName::Quarterfinal,
            Round::ThirdPlace => RoundName::ThirdPlace,
            Round::Number(round) => RoundName::Number {
                number: number(round),
            },
            Round::Lower(round) => RoundName::Lower {
                number: number(round),
            },
            Round::Seeds(first, second) => RoundName::Places {
                first: self.place(first),
                second: self.place(second),
            },
            Round::LastPlace => RoundName::LastPlace,
        }
    }

    /// The later stage that this place of the bracket leads to.
    fn leads_to(&self, place: usize) -> Option<String> {
        let lead = self.stages.lead(self.key, place)?;
        Some(lead.stage.name.to_string())
    }

    fn outcome(&self, of: &Side) -> BracketOutcome {
        let takes = |one: &BracketMatch| one.sides.0 == *of || one.sides.1 == *of;
        let next = (0..).zip(self.bracket.matches.iter());
        if let Some((index, _)) = next.into_iter().find(|(_, (_, one))| takes(one)) {
            return BracketOutcome::PlaysOn { of: index };
        }
        let place = (1..)
            .zip(&self.bracket.ranking)
            .find(|(_, side)| *side == of);
        let Some((place, _)) = place else {
            return BracketOutcome::Out;
        };
        match self.leads_to(place) {
            Some(stage) => BracketOutcome::GoesOn { stage },
            None if place == 1 => BracketOutcome::Champion,
            None => BracketOutcome::Out,
        }
    }

    fn facts(&self, placed: &[Placed<'_>]) -> Vec<BracketFact> {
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
        let count = (1..).take_while(waits).count();
        let (stage, place) = self.stages.source(self.key, count)?;
        // Otherwise they come from several stages, and were not the best of one.
        (place == count).then(|| BracketFact::Skips {
            count: number(count),
            stage: self.name_of(stage),
        })
    }
}

impl BracketView {
    /// Whether a team still has a match in it.
    pub(crate) fn is_waiting_for(&self, team: &str) -> bool {
        let is_it = |side: &BracketSide| side.team.as_deref() == Some(team);
        let mut matches = self.matches.iter().filter(|one| one.score.is_none());
        matches.any(|one| is_it(&one.first) || is_it(&one.second))
    }
}

impl From<BracketPart> for PartName {
    fn from(part: BracketPart) -> Self {
        match part {
            BracketPart::Single => Self::Single,
            BracketPart::Upper => Self::Upper,
            BracketPart::Lower => Self::Lower,
            BracketPart::Final => Self::Final,
        }
    }
}

/// When a match starts. Those of one day come one after the other.
fn hour(placed: &[Placed<'_>], one: &Placed<'_>) -> u8 {
    let date: Date = one.game.date;
    let before = placed.iter().take_while(|other| other.key != one.key);
    let before = before.filter(|other| other.game.date == date);
    before.fold(FIRST_HOUR, |hour, _| (hour + HOURS_APART).min(LAST_HOUR))
}

#[cfg(test)]
mod tests;
