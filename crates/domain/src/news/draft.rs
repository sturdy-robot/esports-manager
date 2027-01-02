// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a portal makes an article about a match of.

use std::collections::{BTreeMap, BTreeSet};

use crate::PlayerId;

use super::excerpt::{ExcerptId, Rule};
use super::quote::{AvailableQuote, QuoteId, Said};
use super::{Gap, PortalId};

/// An excerpt that a portal can use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Available<F> {
    /// When it fits.
    pub rule: Rule<F>,
    /// What the game has to fill in, in any of its languages.
    pub gaps: BTreeSet<Gap>,
    /// The number of the last article that had it. Nothing means never.
    pub last_used: Option<u32>,
}

/// Everything that the portals can use.
#[derive(Debug, Clone, Copy)]
pub struct Words<'a, F> {
    /// What articles are made of.
    pub excerpts: &'a BTreeMap<ExcerptId, Available<F>>,
    /// What people can say.
    pub quotes: &'a BTreeMap<QuoteId, AvailableQuote<F>>,
}

/// A piece of an article, before the game fills it in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passage {
    /// Its words.
    pub excerpt: ExcerptId,
    /// What someone says after them.
    pub said: Option<Said>,
    /// The player that it is about.
    pub player: Option<PlayerId>,
}

/// An article about a match, before the game fills it in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft<F> {
    /// Who writes it.
    pub portal: PortalId,
    /// The storyline that it is about, by its place in the list.
    pub lead: Option<usize>,
    /// What its title is about.
    pub about: Vec<F>,
    /// Its title, its summary and its paragraphs.
    pub passages: Vec<Passage>,
}
