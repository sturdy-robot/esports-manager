// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What is known about the teams of a match that someone won.

use crate::{BestOf, Chance, Count};

use super::fact::TeamFact;

/// A win is an upset below this chance.
const UPSET: u32 = 350;

/// A place in a table says something after this many matches.
const PLAYED: usize = 3;

/// What the news knows about a match that someone won.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Situation {
    /// The chance that the winner had.
    pub chance: Chance,
    /// How long the match could be.
    pub best_of: BestOf,
    /// The games that the winner lost.
    pub lost_games: u8,
    /// By how many games the loser was ahead at most.
    pub loser_led: u8,
    /// Who won.
    pub winner: TeamForm,
    /// Who lost.
    pub loser: TeamForm,
    /// How many matches in a row the winner had won between the two.
    pub winner_won_last: usize,
    /// How many matches in a row the loser had won between the two.
    pub loser_won_last: usize,
    /// How many of their last finals in a row the winner had won, before this one.
    pub finals_won: usize,
    /// What the match decided in a bracket.
    pub stakes: Stakes,
}

/// How a team came into a match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TeamForm {
    /// The matches in a row that it had won.
    pub won: usize,
    /// The matches in a row that it had lost.
    pub lost: usize,
    /// Its place before the match, in a stage with a table.
    pub before: Option<TablePlace>,
    /// Its place after all matches of the day.
    pub now: Option<TablePlace>,
}

/// A place in a table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TablePlace {
    /// The place, from 1.
    pub place: usize,
    /// How many teams the table has.
    pub of: usize,
    /// How many matches the team has played there.
    pub played: usize,
}

/// What a match decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stakes {
    /// For the one that won.
    pub winner: AfterWin,
    /// For the one that lost.
    pub loser: AfterLoss,
}

/// What a win led to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AfterWin {
    /// Nothing special.
    #[default]
    Nothing,
    /// The title.
    Title,
    /// A place in a later stage.
    LaterStage,
    /// Another match of the bracket.
    NextMatch {
        /// Whether everyone knows against whom.
        is_known: bool,
    },
}

/// What a defeat led to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AfterLoss {
    /// Nothing special.
    #[default]
    Nothing,
    /// Another match of the bracket. The team is out if it loses that one too.
    LastChance,
    /// The team can't go on.
    Out,
}

impl TablePlace {
    fn is_early(self) -> bool {
        self.played < PLAYED
    }

    /// Whether the two places are next to each other, and say something already.
    #[must_use]
    pub fn is_next_to(self, other: Self) -> bool {
        !self.is_early() && !other.is_early() && self.place.abs_diff(other.place) == 1
    }

    fn is_in_top(self, count: Count) -> bool {
        !self.is_early() && self.place <= count.get()
    }

    fn is_in_last(self, count: Count) -> bool {
        !self.is_early() && self.place + count.get() > self.of
    }
}

impl Situation {
    /// Whether this is true about the match.
    #[must_use]
    pub fn has(&self, fact: TeamFact) -> bool {
        let Self { winner, loser, .. } = self;
        // In a match of one game, every win would be a sweep in the last game.
        let is_long = self.best_of.games() > 1;
        match fact {
            TeamFact::Upset => self.chance < Chance::out_of_1000(UPSET),
            TeamFact::WinnerWon(least) => winner.won + 1 >= least.get(),
            TeamFact::LoserLost(least) => loser.lost + 1 >= least.get(),
            TeamFact::LoserHadWon(least) => loser.won >= least.get(),
            TeamFact::WinnerHadLost(least) => winner.lost >= least.get(),
            TeamFact::WinnerInTop(count) => winner.before.is_some_and(|at| at.is_in_top(count)),
            TeamFact::LoserInTop(count) => loser.before.is_some_and(|at| at.is_in_top(count)),
            TeamFact::WinnerInLast(count) => winner.before.is_some_and(|at| at.is_in_last(count)),
            TeamFact::LoserInLast(count) => loser.before.is_some_and(|at| at.is_in_last(count)),
            TeamFact::WinnerFirst => winner.now.is_some_and(|at| !at.is_early() && at.place == 1),
            TeamFact::LoserLast => loser
                .now
                .is_some_and(|at| !at.is_early() && at.place == at.of),
            TeamFact::LoserWonLast => self.loser_won_last > 0,
            TeamFact::LoserHadWonAgainst(least) => self.loser_won_last >= least.get(),
            TeamFact::WinnerWonLast(least) => self.winner_won_last >= least.get(),
            TeamFact::Rivals => {
                let places = winner.before.zip(loser.before);
                places.is_some_and(|(one, other)| one.is_next_to(other))
            }
            TeamFact::Final => self.stakes.winner == AfterWin::Title,
            TeamFact::LostFinalsToWinner(least) => {
                self.has(TeamFact::Final) && self.finals_won + 1 >= least.get()
            }
            TeamFact::LoserOut => self.stakes.loser == AfterLoss::Out,
            TeamFact::WinnerIn => self.stakes.winner == AfterWin::LaterStage,
            TeamFact::WinnerPlaysOn => matches!(self.stakes.winner, AfterWin::NextMatch { .. }),
            TeamFact::WinnerWaits => self.stakes.winner == AfterWin::NextMatch { is_known: false },
            TeamFact::LoserLastChance => self.stakes.loser == AfterLoss::LastChance,
            // The news doesn't know yet who won before the career, or what an
            // international event is.
            TeamFact::LoserWasChampion
            | TeamFact::FirstTitle
            | TeamFact::TitleAgain
            | TeamFact::LostFinals(_)
            | TeamFact::Abroad
            | TeamFact::WeakerRegionWon
            | TeamFact::LoserWasBestAtHome => false,
            TeamFact::OneGame => !is_long,
            TeamFact::Series => is_long,
            TeamFact::Sweep => is_long && self.lost_games == 0,
            TeamFact::LastGame => is_long && self.lost_games == self.best_of.games() / 2,
            TeamFact::LoserLed(least) => usize::from(self.loser_led) >= least.get(),
        }
    }

    /// How long the run of a fact is now, if it is about one that can go on.
    #[must_use]
    pub const fn run(&self, fact: TeamFact) -> Option<usize> {
        if let TeamFact::WinnerWon(_) = fact {
            Some(self.winner.won + 1)
        } else if let TeamFact::LoserLost(_) = fact {
            Some(self.loser.lost + 1)
        } else if let TeamFact::WinnerWonLast(_) = fact {
            Some(self.winner_won_last + 1)
        } else {
            None
        }
    }

    /// The number of matches that a text about this fact calls a streak.
    #[must_use]
    pub const fn streak(&self, fact: TeamFact) -> Option<usize> {
        if let TeamFact::LoserHadWon(_) = fact {
            Some(self.loser.won)
        } else if let TeamFact::WinnerHadLost(_) = fact {
            Some(self.winner.lost)
        } else if let TeamFact::LoserHadWonAgainst(_) = fact {
            Some(self.loser_won_last)
        } else if let TeamFact::LostFinalsToWinner(_) = fact {
            Some(self.finals_won + 1)
        } else {
            self.run(fact)
        }
    }
}
