// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What can be true about the teams of a match that someone won.

use std::mem::discriminant;

use crate::{BestOf, Chance, Count};

use super::storyline::Fact;

/// A win is an upset below this chance.
const UPSET: u32 = 350;

/// A place in a table says something after this many matches.
const PLAYED: usize = 3;

/// Something that a storyline needs to be true about the teams, the series or
/// what was at stake.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TeamFact {
    /// The winner had a small chance.
    Upset,
    /// The winner has won this many in a row, with this one.
    WinnerWon(Count),
    /// The loser has lost this many in a row, with this one.
    LoserLost(Count),
    /// The loser had won this many in a row.
    LoserHadWon(Count),
    /// The winner had lost this many in a row.
    WinnerHadLost(Count),
    /// The winner was among the first of the table.
    WinnerInTop(Count),
    /// The loser was among the first of the table.
    LoserInTop(Count),
    /// The winner was among the last of the table.
    WinnerInLast(Count),
    /// The loser was among the last of the table.
    LoserInLast(Count),
    /// The winner is first now.
    WinnerFirst,
    /// The loser is last now.
    LoserLast,
    /// The loser had won the last match between the two.
    LoserWonLast,
    /// The winner has won this many in a row between the two, before this one.
    WinnerWonLast(Count),
    /// The two were next to each other in the table.
    Rivals,
    /// It decided the title.
    Final,
    /// The loser can't go on.
    LoserOut,
    /// The winner has a place in a later stage.
    WinnerIn,
    /// The loser won the last edition.
    LoserWasChampion,
    /// The winner won its first title here.
    FirstTitle,
    /// The winner won its second title in a row.
    TitleAgain,
    /// The loser has now lost this many finals in a row.
    LostFinals(Count),
    /// It is an international event.
    Abroad,
    /// The winner's region is weaker than the loser's.
    WeakerRegionWon,
    /// The loser is the champion or the leader of its own league.
    LoserWasBestAtHome,
    /// The winner lost no game of a longer match.
    Sweep,
    /// The last possible game decided it.
    LastGame,
    /// The loser was ahead by this many games.
    LoserLed(Count),
}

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
    /// Whether the loser had won the last match between the two.
    pub loser_won_last: bool,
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
    /// The title.
    pub is_final: bool,
    /// The loser can't go on.
    pub is_loser_out: bool,
    /// The winner has a place in a later stage.
    pub is_winner_in: bool,
}

impl TablePlace {
    fn is_early(self) -> bool {
        self.played < PLAYED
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
            TeamFact::LoserWonLast => self.loser_won_last,
            TeamFact::WinnerWonLast(least) => self.winner_won_last >= least.get(),
            TeamFact::Rivals => winner.before.zip(loser.before).is_some_and(|(one, other)| {
                !one.is_early() && !other.is_early() && one.place.abs_diff(other.place) == 1
            }),
            TeamFact::Final => self.stakes.is_final,
            TeamFact::LoserOut => self.stakes.is_loser_out,
            TeamFact::WinnerIn => self.stakes.is_winner_in,
            // The game has no past seasons and no international events yet.
            TeamFact::LoserWasChampion
            | TeamFact::FirstTitle
            | TeamFact::TitleAgain
            | TeamFact::LostFinals(_)
            | TeamFact::Abroad
            | TeamFact::WeakerRegionWon
            | TeamFact::LoserWasBestAtHome => false,
            TeamFact::Sweep => is_long && self.lost_games == 0,
            TeamFact::LastGame => is_long && self.lost_games == self.best_of.games() / 2,
            TeamFact::LoserLed(least) => usize::from(self.loser_led) >= least.get(),
        }
    }

    /// How long the run of a fact is now, if it is about one that can go on.
    #[must_use]
    pub const fn run(&self, fact: TeamFact) -> Option<usize> {
        match fact {
            TeamFact::WinnerWon(_) => Some(self.winner.won + 1),
            TeamFact::LoserLost(_) => Some(self.loser.lost + 1),
            TeamFact::WinnerWonLast(_) => Some(self.winner_won_last + 1),
            TeamFact::Upset
            | TeamFact::LoserHadWon(_)
            | TeamFact::WinnerHadLost(_)
            | TeamFact::WinnerInTop(_)
            | TeamFact::LoserInTop(_)
            | TeamFact::WinnerInLast(_)
            | TeamFact::LoserInLast(_)
            | TeamFact::WinnerFirst
            | TeamFact::LoserLast
            | TeamFact::LoserWonLast
            | TeamFact::Rivals
            | TeamFact::Final
            | TeamFact::LoserOut
            | TeamFact::WinnerIn
            | TeamFact::LoserWasChampion
            | TeamFact::FirstTitle
            | TeamFact::TitleAgain
            | TeamFact::LostFinals(_)
            | TeamFact::Abroad
            | TeamFact::WeakerRegionWon
            | TeamFact::LoserWasBestAtHome
            | TeamFact::Sweep
            | TeamFact::LastGame
            | TeamFact::LoserLed(_) => None,
        }
    }
}

impl Fact for TeamFact {
    fn is_like(&self, other: &Self) -> bool {
        discriminant(self) == discriminant(other)
    }

    fn excludes(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Self::Sweep, Self::LastGame | Self::LoserLed(_))
                | (Self::WinnerWon(_), Self::WinnerHadLost(_))
                | (Self::LoserLost(_), Self::LoserHadWon(_))
                | (Self::LoserWonLast, Self::WinnerWonLast(_))
                | (Self::FirstTitle, Self::TitleAgain)
        )
    }
}

#[cfg(test)]
mod tests;
