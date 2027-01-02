// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What every fact about a match has in common, and how a file names one.

use std::mem::discriminant;

use crate::Count;

use super::Gap;

/// Something that can be true about a match.
pub trait Fact: Copy + PartialEq {
    /// Whether both say the same thing, perhaps with another number.
    fn is_like(&self, other: &Self) -> bool;

    /// Whether the other one can never be true together with this one. One of the
    /// two directions is enough.
    fn excludes(&self, other: &Self) -> bool;

    /// What a paragraph about it is about.
    fn theme(&self) -> Theme;

    /// Which team it is about.
    fn party(&self) -> Party;

    /// What a text about it can name, besides what every match has.
    fn gaps(&self) -> &'static [Gap];

    /// Whether it is about what two rivals said before the match. Both can speak
    /// after it.
    fn is_about_words(&self) -> bool {
        false
    }

    /// Whether it is about a player who provokes a rival after winning.
    fn is_after_win(&self) -> bool {
        false
    }
}

/// What a paragraph is about. Later ones come later in an article.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Theme {
    /// How someone played.
    Player,
    /// The match and its games.
    Match,
    /// The table.
    Table,
}

/// One of the two teams of a match that someone won.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Party {
    /// The one that won.
    Winner,
    /// The one that lost.
    Loser,
}

/// A kind of fact that files can name.
pub trait Listed: Fact + 'static {
    /// Every one, by its name.
    const ALL: &'static [(&'static str, Form<Self>)];

    /// Its number, if it has one.
    fn number(&self) -> Option<u32>;

    /// The name in files.
    #[must_use]
    fn name(&self) -> &'static str {
        let mut all = Self::ALL.iter();
        let own = all.find(|(_, form)| form.example().is_like(self));
        own.map_or("", |(name, _)| name)
    }

    /// Finds a fact by its name.
    ///
    /// # Errors
    ///
    /// Returns what is wrong with the name or the number.
    fn named(name: &str, number: Option<i64>) -> Result<Self, BadFact> {
        let mut all = Self::ALL.iter();
        let (_, form) = all.find(|(own, _)| *own == name).ok_or(BadFact::Unknown)?;
        match (form, number) {
            (Form::Plain(fact), None) => Ok(*fact),
            (Form::Plain(_), Some(_)) => Err(BadFact::NoNumber),
            (Form::Count(make), number) => {
                let count = number.and_then(Count::new);
                count.map(make).ok_or(BadFact::Count)
            }
            (Form::Amount(make), number) => {
                let amount = number.and_then(amount).ok_or(BadFact::Amount)?;
                Ok(make(amount))
            }
        }
    }
}

/// How a fact is written.
#[derive(Debug)]
pub enum Form<F> {
    /// By its name.
    Plain(F),
    /// With a small number, such as `WinnerWon(3)`.
    Count(fn(Count) -> F),
    /// With a number that can be high, such as an amount of gold.
    Amount(fn(u32) -> F),
}

impl<F: Copy> Form<F> {
    fn example(&self) -> F {
        match self {
            Self::Plain(fact) => *fact,
            Self::Count(make) => make(Count::ONE),
            Self::Amount(make) => make(1),
        }
    }
}

/// Why a file doesn't name a fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadFact {
    /// Nothing has that name.
    Unknown,
    /// It has no number.
    NoNumber,
    /// It needs a number from 1 to 64.
    Count,
    /// It needs a number above 0.
    Amount,
}

/// Whether two facts of the same kind only differ in their number.
pub fn is_same_kind<F>(one: &F, other: &F) -> bool {
    discriminant(one) == discriminant(other)
}

/// An amount that a fact can have, which is never nothing.
fn amount(number: i64) -> Option<u32> {
    u32::try_from(number).ok().filter(|amount| *amount != 0)
}

#[cfg(test)]
mod tests {
    use super::amount;

    // spec: PKGE-038
    #[test]
    fn an_amount_is_never_nothing() {
        let all = [-1, 0, 1, 3000, i64::MAX].map(amount);
        assert_eq!(all, [None, None, Some(1), Some(3000), None]);
    }
}
