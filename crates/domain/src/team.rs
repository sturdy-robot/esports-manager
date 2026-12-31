// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::Name;

/// An esports team.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    /// The full name.
    pub name: Name,
    /// The short form, for tables and scoreboards.
    pub tag: Tag,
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
}

#[cfg(test)]
mod tests {
    use super::Tag;

    #[test]
    fn a_tag_is_short_and_loud() {
        for tag in ["T1", "JAC", "G2AB"] {
            assert!(Tag::new(tag).is_some(), "{tag}");
        }
        for wrong in ["", "J", "JACAR", "jac", "J C", "JÉ"] {
            assert_eq!(Tag::new(wrong), None, "{wrong}");
        }
    }
}
