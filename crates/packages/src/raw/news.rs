// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the news is made of.

use domain::{About, Headline, Locale, Name, Paragraph, PortalId};
use serde::Deserialize;

use crate::checked::{Checked, Pairs};

/// In `portals`: a site that publishes news.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Portal {
    /// The name people see.
    pub(crate) name: Checked<Name>,
    /// Its logo, by the same rules as a team's.
    pub(crate) logo: Option<String>,
    /// The kinds of news it writes, such as `[Results]`.
    pub(crate) writes: Vec<NewsKind>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) enum NewsKind {
    Results,
    Transfers,
    Rumours,
    Patches,
    Awards,
    Interviews,
    Satire,
    Community,
}

/// In `scenes`: the drawing behind an article.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Scene {
    /// An SVG file of the same package, twice as wide as it is high. It writes
    /// the colours of the two teams as `var(--a)` and `var(--b)`.
    pub(crate) picture: String,
    /// The kind of news it is for.
    pub(crate) kind: NewsKind,
    /// The only event it is for. Leave it out if it suits any news of the kind.
    pub(crate) event: Option<MatchEvent>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) enum MatchEvent {
    Upset,
    WinningStreak,
    LosingStreak,
    Leader,
    Close,
    Sweep,
    Win,
}

/// In `stories`: something that a portal tells.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Story {
    /// Who tells it, such as `"portal:menos"`.
    pub(crate) portal: Checked<PortalId>,
    /// When it fits. `Anytime` is for satire, and the others are about a match.
    pub(crate) when: Occasion,
    /// Whether it is hard on the loser. Without it, it isn't.
    pub(crate) harsh: Option<bool>,
    /// Its words in each language, such as `"en"` or `"pt-BR"`. Someone whose
    /// language isn't there reads it in English, or else in the first one.
    pub(crate) text: Pairs<Checked<Locale>, StoryText>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) enum Occasion {
    Upset,
    WinningStreak,
    LosingStreak,
    Leader,
    Close,
    Sweep,
    Win,
    Anytime,
}

/// A story in one language. The game fills in `{$winner}`, `{$loser}`,
/// `{$score}` and `{$league}`, and `{$streak}` in a story about one.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StoryText {
    /// The biggest words.
    pub(crate) headline: Checked<Headline>,
    /// What comes under it in a list.
    pub(crate) summary: Checked<About>,
    /// The article, from one to five paragraphs.
    pub(crate) body: Vec<Checked<Paragraph>>,
}
