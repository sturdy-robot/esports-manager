// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the news is made of.

use domain::{About, Headline, Locale, Name, Paragraph, PortalId, RegionId, StorylineId};
use serde::Deserialize;

use crate::checked::{Checked, Pairs, WrittenFact};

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
    /// Where its readers are, such as `"region:brazil"`. Without it, they are
    /// everywhere.
    pub(crate) region: Option<Checked<RegionId>>,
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
    /// The facts that it needs, such as `[Upset]`. Leave it out if it suits any
    /// news of the kind.
    pub(crate) when: Option<Vec<WrittenFact>>,
}

/// In `storylines`: what makes a match worth telling.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Storyline {
    /// How much fans talk about it. The biggest one leads an article.
    pub(crate) size: Size,
    /// What has to be true, such as `[LoserHadWon(6), WinnerInLast(2)]`.
    pub(crate) facts: Vec<WrittenFact>,
    /// The storylines that it takes the place of when they fit too.
    pub(crate) before: Option<Vec<Checked<StorylineId>>>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) enum Size {
    Small,
    Big,
    Huge,
    Historic,
}

/// In `excerpts`: a piece of an article about a match.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Excerpt {
    /// Who writes it, such as `"portal:menos"`.
    pub(crate) portal: Checked<PortalId>,
    /// Where it goes in the article.
    pub(crate) part: Part,
    /// The storyline that it tells. Leave it out for one that needs facts, or that
    /// fits any match.
    pub(crate) storyline: Option<Checked<StorylineId>>,
    /// The facts that it needs, such as `[GreatDay]`.
    pub(crate) when: Option<Vec<WrittenFact>>,
    /// The facts that it doesn't go with.
    pub(crate) unless: Option<Vec<WrittenFact>>,
    /// Whether it is only for a match in which a team of the portal's region beat
    /// one from elsewhere, or lost to it.
    pub(crate) side: Option<Side>,
    /// Whether it is hard on the loser. Without it, it isn't.
    pub(crate) harsh: Option<bool>,
    /// Its words in each language, such as `"en"` or `"pt-BR"`. The game fills in
    /// `{$winner}`, `{$loser}`, `{$score}`, `{$league}` and what its facts have.
    pub(crate) text: Pairs<Checked<Locale>, String>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) enum Part {
    Title,
    Summary,
    Result,
    Detail,
    WinnerSays,
    LoserSays,
    Next,
    TauntTitle,
    TauntSummary,
    Opening,
    TalkerSays,
    TargetSays,
    Record,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) enum Side {
    Won,
    Lost,
}

/// In `quotes`: what someone says about a match, after a `WinnerSays` or `LoserSays`
/// excerpt of any portal.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Quote {
    /// Who says it.
    pub(crate) by: Voice,
    /// What they are like. Leave it out if anyone can say it.
    pub(crate) nature: Option<Nature>,
    /// The facts that it needs. Leave it out if it fits any match.
    pub(crate) when: Option<Vec<WrittenFact>>,
    /// The facts that it doesn't go with.
    pub(crate) unless: Option<Vec<WrittenFact>>,
    /// The exact words in each language, without quotation marks. `{$speaker}` is
    /// the one who talks.
    pub(crate) text: Pairs<Checked<Locale>, String>,
    /// A few of those words in each language, for a title. Only a quote by `Talker`
    /// has them.
    pub(crate) short: Option<Pairs<Checked<Locale>, String>>,
}

/// `Player` is the one that the facts are about, and `Teammate` plays with them.
/// Before a match, `Talker` provokes a rival, and `Target` is the rival who answers.
#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) enum Voice {
    Winner,
    Loser,
    Teammate,
    Player,
    Talker,
    Target,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) enum Nature {
    Ambitious,
    EasyGoing,
    Loyal,
    Restless,
    HotHeaded,
    Calm,
    HardWorking,
    LaidBack,
    Proud,
    Modest,
    TeamPlayer,
    Reserved,
}

/// In `stories`: satire, which is about nothing that happened.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Story {
    /// Who tells it, such as `"portal:menos"`.
    pub(crate) portal: Checked<PortalId>,
    /// Its words in each language, such as `"en"` or `"pt-BR"`. Someone whose
    /// language isn't there reads it in English, or else in the first one.
    pub(crate) text: Pairs<Checked<Locale>, StoryText>,
}

/// A story in one language. Words such as `{bread/cake}` are alternatives, and
/// the game picks one.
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
