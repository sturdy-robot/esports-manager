// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{Colour, Id, Kind, Name, WordGenders};

/// Marks the id of a region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RegionKind {}

impl Kind for RegionKind {
    const NAME: &'static str = "region";
}

/// Names a region, such as `region:brazil`.
pub type RegionId = Id<RegionKind>;

/// A part of the world with its own teams, such as Brazil or Europe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Region {
    /// What people call it.
    pub name: Name,
}

/// An esports team.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    /// The full name.
    pub name: Name,
    /// The short form, for tables and scoreboards.
    pub tag: Tag,
    /// Where it plays.
    pub region: RegionId,
    /// The main colour of its logo, if the package says.
    pub colour: Option<Colour>,
    /// The gender of its name, for texts.
    pub genders: WordGenders,
}

/// Two to four capital letters or digits, such as `JAC`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag(String);

impl Tag {
    /// Makes a tag, or nothing if the text isn't one.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let is_allowed = |byte: u8| byte.is_ascii_uppercase() || byte.is_ascii_digit();
        let is_tag = (2..=4).contains(&text.len()) && text.bytes().all(is_allowed);
        is_tag.then(|| Self(text.to_owned()))
    }

    /// The tag as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::Tag;

    #[test]
    fn a_tag_is_short_and_loud() {
        for tag in ["T1", "JAC", "G2AB"] {
            assert_eq!(Tag::new(tag).unwrap().as_str(), tag);
        }
        for wrong in ["", "J", "JACAR", "jac", "J C", "JÉ"] {
            assert_eq!(Tag::new(wrong), None, "{wrong}");
        }
    }
}
