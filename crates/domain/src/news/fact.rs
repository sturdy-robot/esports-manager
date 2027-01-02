// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What can be true about the teams of a match that someone won.

use crate::{BestOf, Chance, Count};

use super::listed::{Fact, Form, Listed, Party, Theme, is_same_kind};
use super::template::Gap;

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
    /// The winner plays another match of the bracket.
    WinnerPlaysOn,
    /// The winner plays another match of the bracket, and nobody knows yet against
    /// whom.
    WinnerWaits,
    /// The loser plays another match of the bracket, and can't lose that one too.
    LoserLastChance,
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
    /// The loser won the title of its own league, or leads it.
    LoserWasBestAtHome,
    /// The match was a single game.
    OneGame,
    /// The match could have more than one game.
    Series,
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
            TeamFact::Final => self.stakes.winner == AfterWin::Title,
            TeamFact::LoserOut => self.stakes.loser == AfterLoss::Out,
            TeamFact::WinnerIn => self.stakes.winner == AfterWin::LaterStage,
            TeamFact::WinnerPlaysOn => matches!(self.stakes.winner, AfterWin::NextMatch { .. }),
            TeamFact::WinnerWaits => self.stakes.winner == AfterWin::NextMatch { is_known: false },
            TeamFact::LoserLastChance => self.stakes.loser == AfterLoss::LastChance,
            // The game has no past seasons and no international events yet.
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
        } else {
            self.run(fact)
        }
    }
}

impl Fact for TeamFact {
    fn is_like(&self, other: &Self) -> bool {
        is_same_kind(self, other)
    }

    fn excludes(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Self::Sweep, Self::LastGame | Self::LoserLed(_))
                | (
                    Self::OneGame,
                    Self::Series | Self::Sweep | Self::LastGame | Self::LoserLed(_)
                )
                | (Self::WinnerWon(_), Self::WinnerHadLost(_))
                | (Self::LoserLost(_), Self::LoserHadWon(_))
                | (Self::LoserWonLast, Self::WinnerWonLast(_))
                | (Self::FirstTitle, Self::TitleAgain)
                | (
                    Self::WinnerPlaysOn | Self::WinnerWaits,
                    Self::Final | Self::WinnerIn
                )
                | (Self::LoserLastChance, Self::Final | Self::LoserOut)
        )
    }

    fn theme(&self) -> Theme {
        let is_table = matches!(
            self,
            Self::WinnerInTop(_)
                | Self::LoserInTop(_)
                | Self::WinnerInLast(_)
                | Self::LoserInLast(_)
                | Self::WinnerFirst
                | Self::LoserLast
                | Self::Rivals
        );
        if is_table { Theme::Table } else { Theme::Match }
    }

    fn party(&self) -> Party {
        let is_loser = matches!(
            self,
            Self::LoserLost(_)
                | Self::LoserHadWon(_)
                | Self::LoserInTop(_)
                | Self::LoserInLast(_)
                | Self::LoserLast
                | Self::LoserOut
                | Self::LoserLastChance
                | Self::LoserWasChampion
                | Self::LostFinals(_)
                | Self::LoserWasBestAtHome
                | Self::LoserLed(_)
        );
        if is_loser {
            Party::Loser
        } else {
            Party::Winner
        }
    }

    fn gaps(&self) -> &'static [Gap] {
        let has_streak = matches!(
            self,
            Self::WinnerWon(_)
                | Self::LoserLost(_)
                | Self::LoserHadWon(_)
                | Self::WinnerHadLost(_)
                | Self::WinnerWonLast(_)
        );
        if has_streak { &[Gap::STREAK] } else { &[] }
    }
}

impl Listed for TeamFact {
    const ALL: &'static [(&'static str, Form<Self>)] = &[
        ("Upset", Form::Plain(Self::Upset)),
        ("WinnerWon", Form::Count(Self::WinnerWon)),
        ("LoserLost", Form::Count(Self::LoserLost)),
        ("LoserHadWon", Form::Count(Self::LoserHadWon)),
        ("WinnerHadLost", Form::Count(Self::WinnerHadLost)),
        ("WinnerInTop", Form::Count(Self::WinnerInTop)),
        ("LoserInTop", Form::Count(Self::LoserInTop)),
        ("WinnerInLast", Form::Count(Self::WinnerInLast)),
        ("LoserInLast", Form::Count(Self::LoserInLast)),
        ("WinnerFirst", Form::Plain(Self::WinnerFirst)),
        ("LoserLast", Form::Plain(Self::LoserLast)),
        ("LoserWonLast", Form::Plain(Self::LoserWonLast)),
        ("WinnerWonLast", Form::Count(Self::WinnerWonLast)),
        ("Rivals", Form::Plain(Self::Rivals)),
        ("Final", Form::Plain(Self::Final)),
        ("LoserOut", Form::Plain(Self::LoserOut)),
        ("WinnerIn", Form::Plain(Self::WinnerIn)),
        ("WinnerPlaysOn", Form::Plain(Self::WinnerPlaysOn)),
        ("WinnerWaits", Form::Plain(Self::WinnerWaits)),
        ("LoserLastChance", Form::Plain(Self::LoserLastChance)),
        ("LoserWasChampion", Form::Plain(Self::LoserWasChampion)),
        ("FirstTitle", Form::Plain(Self::FirstTitle)),
        ("TitleAgain", Form::Plain(Self::TitleAgain)),
        ("LostFinals", Form::Count(Self::LostFinals)),
        ("Abroad", Form::Plain(Self::Abroad)),
        ("WeakerRegionWon", Form::Plain(Self::WeakerRegionWon)),
        ("LoserWasBestAtHome", Form::Plain(Self::LoserWasBestAtHome)),
        ("OneGame", Form::Plain(Self::OneGame)),
        ("Series", Form::Plain(Self::Series)),
        ("Sweep", Form::Plain(Self::Sweep)),
        ("LastGame", Form::Plain(Self::LastGame)),
        ("LoserLed", Form::Count(Self::LoserLed)),
    ];

    fn number(&self) -> Option<u32> {
        if let Self::WinnerWon(count)
        | Self::LoserLost(count)
        | Self::LoserHadWon(count)
        | Self::WinnerHadLost(count)
        | Self::WinnerInTop(count)
        | Self::LoserInTop(count)
        | Self::WinnerInLast(count)
        | Self::LoserInLast(count)
        | Self::WinnerWonLast(count)
        | Self::LostFinals(count)
        | Self::LoserLed(count) = self
        {
            u32::try_from(count.get()).ok()
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests;
