// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What can be true about the teams of a match that someone won.

use crate::Count;

use super::listed::{Fact, Form, Listed, Party, Theme, is_same_kind};
use super::template::Gap;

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
    /// The loser had won this many in a row between the two.
    LoserHadWonAgainst(Count),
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
    /// The loser has now lost this many finals in a row to this winner.
    LostFinalsToWinner(Count),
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
                | (
                    Self::LoserWonLast | Self::LoserHadWonAgainst(_),
                    Self::WinnerWonLast(_)
                )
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
                | Self::LostFinalsToWinner(_)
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
                | Self::LoserHadWonAgainst(_)
                | Self::LostFinalsToWinner(_)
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
        ("LoserHadWonAgainst", Form::Count(Self::LoserHadWonAgainst)),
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
        ("LostFinalsToWinner", Form::Count(Self::LostFinalsToWinner)),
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
        | Self::LoserHadWonAgainst(count)
        | Self::LostFinals(count)
        | Self::LostFinalsToWinner(count)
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
