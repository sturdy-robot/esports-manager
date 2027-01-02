// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::{BadStage, Date};

use crate::Version;

/// Something wrong in a file of a package. It has no sentence, because the text
/// depends on the user's language (ADR 0006).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Problem {
    /// The file or folder.
    pub file: String,
    /// Where in the file, unless the whole file is the problem.
    pub place: Option<Place>,
    /// The field, such as `skills.laning`.
    pub field: Option<String>,
    /// What is wrong.
    pub reason: Reason,
}

/// A position in a text file. Both numbers start at 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    /// The line.
    pub line: usize,
    /// The character in the line.
    pub column: usize,
}

/// What is wrong with a file or a value.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reason {
    /// The file can't be read, or isn't text.
    Unreadable,
    /// The game doesn't read files like this one.
    NotRon,
    /// The folder has no `manifest.ron`.
    NoManifest,
    /// The package was made for another version of the format.
    UnknownFormat(u32),
    /// The same package is in the world twice.
    RepeatedPackage(String),
    /// The package needs one that doesn't come before it.
    MissingPackage(String),
    /// The package needs a newer version of another one.
    OldPackage {
        /// The other package.
        id: String,
        /// The oldest version that would do.
        needed: Version,
        /// The version that is there.
        found: Version,
    },
    /// The package already has a thing with this id.
    SameId {
        /// The id.
        id: String,
        /// The file with the first one.
        first: String,
    },
    /// The text isn't valid RON.
    Grammar(Grammar),
    /// The value is of another type.
    WrongType(ValueType),
    /// A whole number is too small or too big for its field.
    NumberTooFar,
    /// Nothing reads this field.
    UnknownField {
        /// The field that was written.
        found: String,
        /// The fields that exist there.
        known: Vec<String>,
    },
    /// A field that must be there isn't.
    MissingField(String),
    /// The same field or key was written twice.
    Repeated(String),
    /// The word isn't one of the options.
    UnknownOption {
        /// The word that was written.
        found: String,
        /// The words that are allowed.
        known: Vec<String>,
    },
    /// The value breaks a rule of the game.
    NotAllowed {
        /// The rule.
        rule: Rule,
        /// The value that was written.
        found: String,
    },
    /// Nothing in the world has this id.
    NoSuchThing(String),
    /// The list must have something.
    Empty,
    /// The list of weekdays is empty or repeats one.
    BadWeekdays,
    /// A stage of a tournament can't be played.
    Stage(BadStage),
    /// A stage has matches before or after the first season. The next season would
    /// begin before they are over.
    OutsideSeason {
        /// The first day of the season.
        first: Date,
        /// Its last day.
        last: Date,
    },
    /// Something is wrong with a picture.
    Picture(BadPicture),
    /// Something is wrong with a story or a scene.
    News(BadNews),
    /// Every skill of a role has a weight of zero.
    NoWeights,
    /// No package says when a career starts.
    NoStart,
    /// No package has a background for the user's coach.
    NoBackground,
}

/// What is wrong with a story or a scene.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum BadNews {
    /// The portal doesn't write this kind of news.
    OtherPortal {
        /// The portal.
        portal: String,
        /// The kind of the story.
        kind: String,
        /// The kinds that the portal writes.
        writes: Vec<String>,
    },
    /// Only a scene for results can need facts about a match.
    FactsWithoutMatch,
    /// An excerpt tells a storyline or needs facts, and not both.
    TwoSubjects,
    /// A detail has to be about something.
    DetailForAny,
    /// The same fact is there twice.
    SameFact(String),
    /// These two facts are never true together.
    NeverTogether(String, String),
    /// A text doesn't name what it has to, such as who beat whom.
    MissingNames {
        /// What it has to name.
        names: Vec<String>,
        /// The language in which it doesn't.
        language: String,
    },
    /// A quote needs facts about a player exactly when its speaker is that player or
    /// a teammate.
    UnknownSpeaker,
    /// A fact about a result is in a text that comes before the match, or the other
    /// way round.
    OtherMoment(String),
    /// The few words of a quote for a title are missing, aren't in the quote, or
    /// nobody needs them.
    NotInQuote,
    /// A portal can't write about every match, because nothing fits any match.
    NoPart {
        /// The portal.
        portal: String,
        /// The part of an article that is missing.
        part: String,
    },
    /// The excerpts of a portal have no language in common.
    NoSharedLanguage(String),
    /// The article is empty or too long.
    Paragraphs {
        /// The most it can have.
        most: usize,
    },
}

/// What is wrong with a picture.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum BadPicture {
    /// The package has no picture in this file.
    Missing(String),
    /// The file isn't a picture that the game can read.
    Unknown,
    /// A team's logo is a picture of another kind.
    LogoNotSvg(String),
    /// A scene isn't an SVG twice as wide as it is high.
    NotAScene(String),
    /// The sides of a picture of pixels aren't the same.
    NotSquare {
        /// How wide it is, in pixels.
        width: u32,
        /// How high it is, in pixels.
        height: u32,
    },
    /// It has more pixels than the game shows.
    Large {
        /// How wide and how high it is, in pixels.
        side: u32,
        /// The longest side, in pixels.
        most: u32,
    },
    /// The file is too big to keep in every save.
    Heavy {
        /// The biggest one, in kilobytes.
        most: u64,
    },
}

/// A mistake in how a file is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grammar {
    /// A comma is missing.
    Comma,
    /// A text has no closing quote.
    Quote,
    /// There is more after the end.
    ExtraText,
    /// Anything else.
    Other,
}

/// The type a field needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ValueType {
    /// A whole number.
    Number,
    /// Text between quotes.
    Text,
    /// Values between `[` and `]`.
    List,
    /// Keys and values between `{` and `}`.
    Map,
    /// Fields between `(` and `)`.
    Fields,
}

/// A rule that a value must follow, with its limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    /// [`domain::Name`].
    Name {
        /// The longest one, in characters.
        most: usize,
    },
    /// [`domain::About`].
    About {
        /// The longest one, in characters.
        most: usize,
    },
    /// [`domain::Headline`].
    Headline {
        /// The longest one, in characters.
        most: usize,
    },
    /// [`domain::Paragraph`].
    Paragraph {
        /// The longest one, in characters.
        most: usize,
    },
    /// [`domain::Tag`].
    Tag,
    /// [`domain::Skill`].
    Skill {
        /// The lowest one.
        least: u8,
        /// The highest one.
        most: u8,
    },
    /// [`domain::Count`].
    Count {
        /// The lowest one.
        least: u8,
        /// The highest one.
        most: u8,
    },
    /// A number that can be high, such as an amount of gold.
    Amount,
    /// [`domain::BestOf`].
    BestOf {
        /// The longest one.
        most: u8,
    },
    /// [`domain::Date`].
    Date,
    /// [`domain::StartDates`].
    StartDates,
    /// [`domain::Country`].
    Country,
    /// [`domain::Language`].
    Language,
    /// [`domain::Locale`].
    Locale,
    /// [`domain::Colour`].
    Colour,
    /// [`domain::PortalId`].
    PortalId,
    /// [`domain::SceneId`].
    SceneId,
    /// [`domain::StoryId`].
    StoryId,
    /// [`domain::StorylineId`].
    StorylineId,
    /// [`domain::ExcerptId`].
    ExcerptId,
    /// A quote's id, such as `quote:won_any_1`.
    QuoteId,
    /// [`domain::RegionId`].
    RegionId,
    /// [`domain::BackgroundId`].
    BackgroundId,
    /// [`domain::TeamId`].
    TeamId,
    /// [`domain::PlayerId`].
    PlayerId,
    /// [`domain::TournamentId`].
    TournamentId,
    /// [`domain::Key`].
    Key,
    /// [`moba::RoleId`].
    RoleId,
    /// [`crate::PackageId`].
    PackageId,
    /// [`Version`].
    Version,
}
