// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What people say about a match.

use std::collections::BTreeSet;

use crate::{Description, Id, Keyed, Kind, Line, Locale, PlayerId};

use super::listed::{Fact, Party, Theme};
use super::{Gap, Template};

/// Marks the id of a quote.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum QuoteKind {}

impl Kind for QuoteKind {
    const NAME: &'static str = "quote";
}

/// Names a quote, such as `quote:won_final_2`.
pub type QuoteId = Id<QuoteKind>;

/// A few words of a quote, which have to fit in a title.
pub type ShortQuote = Line<60>;

/// Who says something, as the match sees them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Voice {
    /// Someone in the team that won.
    Winner,
    /// Someone in the team that lost.
    Loser,
    /// Someone who played with the player that the facts are about.
    Teammate,
    /// The player that the facts are about.
    Player,
    /// Someone who provokes a rival before a match.
    Talker,
    /// The rival, who answers.
    Target,
}

impl Voice {
    /// Every one of them.
    pub const ALL: [Self; 6] = [
        Self::Winner,
        Self::Loser,
        Self::Teammate,
        Self::Player,
        Self::Talker,
        Self::Target,
    ];

    /// Whether they speak before a match, and not about its result.
    #[must_use]
    pub const fn is_before_match(self) -> bool {
        matches!(self, Self::Talker | Self::Target)
    }
}

/// When someone can say something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuoteRule<F> {
    /// Who says it.
    pub voice: Voice,
    /// What the one who says it is like. Without it, anyone can.
    pub nature: Option<Description>,
    /// The facts that it needs. Without any, it fits every match.
    pub when: Vec<F>,
    /// Facts that it doesn't go with.
    pub unless: Vec<F>,
}

/// What someone says, in every language that it has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quote<F> {
    /// When it fits.
    pub rule: QuoteRule<F>,
    /// The exact words. The first language comes first.
    pub texts: Keyed<Template, Locale>,
    /// The few of those words that a title has. Only a talker's quote has them.
    pub short: Option<Keyed<ShortQuote, Locale>>,
}

/// A quote that an article can have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailableQuote<F> {
    /// When it fits.
    pub rule: QuoteRule<F>,
    /// What the game has to fill in, in any of its languages.
    pub gaps: BTreeSet<Gap>,
    /// The number of the last article that had it. Nothing means never.
    pub last_used: Option<u32>,
}

/// What someone said in an article.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    /// The exact words.
    pub quote: QuoteId,
    /// Who said them.
    pub speaker: PlayerId,
}

/// What the news knows about those who can speak after a match.
pub trait Speakers {
    /// The team that someone played for.
    fn party(&self, player: &PlayerId) -> Option<Party>;

    /// Whether a reporter would ask them. Nobody has to explain their own bad game.
    fn is_asked(&self, player: &PlayerId) -> bool;

    /// Whether this describes them.
    fn is(&self, player: &PlayerId, nature: Description) -> bool;
}

impl<F: Fact> QuoteRule<F> {
    /// The most characters that a quote can have.
    pub const MOST: usize = 300;

    /// Whether its facts say who speaks. Only a teammate or the player needs facts
    /// about a player, because otherwise nobody knows which one.
    #[must_use]
    pub fn knows_who(&self) -> bool {
        let is_about_player = self.when.iter().any(|fact| fact.theme() == Theme::Player);
        let needs_player = matches!(self.voice, Voice::Teammate | Voice::Player);
        is_about_player == needs_player
    }
}

#[cfg(test)]
mod tests {
    use super::{QuoteRule, Voice};
    use crate::{Fact, PlayerFact, TeamFact};

    fn knows_who<F: Fact>(voice: Voice, when: Vec<F>) -> bool {
        let rule = QuoteRule {
            voice,
            nature: None,
            when,
            unless: Vec::new(),
        };
        rule.knows_who()
    }

    // spec: PKGE-039
    #[test]
    fn only_a_quote_by_or_near_a_player_needs_facts_about_one() {
        let best = || vec![PlayerFact::Best];
        let about_teams = [Voice::Winner, Voice::Loser];
        assert!(
            about_teams
                .iter()
                .all(|voice| knows_who(*voice, vec![TeamFact::Upset]))
        );
        assert!(
            about_teams
                .iter()
                .all(|voice| knows_who::<TeamFact>(*voice, Vec::new()))
        );
        assert!(!about_teams.iter().any(|voice| knows_who(*voice, best())));
        let near_a_player = [Voice::Teammate, Voice::Player];
        assert!(near_a_player.iter().all(|voice| knows_who(*voice, best())));
        assert!(
            !near_a_player
                .iter()
                .any(|voice| knows_who(*voice, vec![TeamFact::Upset]))
        );
    }

    #[test]
    fn only_a_talker_and_their_target_speak_before_a_match() {
        let before = Voice::ALL.into_iter().filter(|one| one.is_before_match());
        let before: Vec<Voice> = before.collect();
        assert_eq!(before, [Voice::Talker, Voice::Target]);
    }
}
