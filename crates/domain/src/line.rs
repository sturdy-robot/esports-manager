// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;

/// A name as people read it. Every screen has room for the longest one.
pub type Name = Line<40>;

/// What something is, in a sentence or two.
pub type About = Line<160>;

/// Text for people, in one line of 1 to `MOST` characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line<const MOST: usize>(String);

impl<const MOST: usize> Line<MOST> {
    /// The most characters it can have.
    pub const MOST: usize = MOST;

    /// Makes a line, or nothing if it is empty, too long, has a line break, or
    /// has a space at either end.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let length = text.chars().count();
        let is_line = (1..=MOST).contains(&length)
            && text.trim() == text
            && !text.chars().any(char::is_control);
        is_line.then(|| Self(text.to_owned()))
    }
}

impl<const MOST: usize> fmt::Display for Line<MOST> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::Name;

    #[test]
    fn a_name_is_one_short_line() {
        let longest = "é".repeat(Name::MOST);
        for name in ["Jacaré Esports", "7", &longest] {
            assert_eq!(Name::new(name).unwrap().to_string(), name);
        }
        let too_long = "a".repeat(Name::MOST + 1);
        for wrong in ["", " ", " Pavio", "Pavio ", "Pa\nvio", &too_long] {
            assert_eq!(Name::new(wrong), None, "{wrong:?}");
        }
    }
}
