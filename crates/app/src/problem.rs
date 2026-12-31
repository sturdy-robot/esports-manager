// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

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
    /// The game has no use for a file or folder with this name.
    UnknownFile {
        /// The names that a package can have.
        known: Vec<String>,
    },
    /// A folder of things has something that isn't a `.ron` file.
    NotRon,
    /// The file's name can't be an id.
    BadFileName,
    /// The folder has no `manifest.ron`.
    NoManifest,
    /// The package was made for another version of the format.
    UnknownFormat(u32),
    /// The same package is in the world twice.
    RepeatedPackage(String),
    /// The package needs one that doesn't come before it.
    MissingPackage(String),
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
    /// Every skill of a role has a weight of zero.
    NoWeights,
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
    /// [`domain::Tag`].
    Tag,
    /// [`domain::Skill`].
    Skill {
        /// The lowest one.
        least: u8,
        /// The highest one.
        most: u8,
    },
    /// [`domain::Date`].
    Date,
    /// [`domain::Country`].
    Country,
    /// [`domain::Language`].
    Language,
    /// [`domain::TeamId`].
    TeamId,
    /// [`moba::RoleId`].
    RoleId,
    /// [`crate::PackageId`].
    PackageId,
}
