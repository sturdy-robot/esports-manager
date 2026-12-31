// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;

/// A name as people read it: one line of 1 to 40 characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name(String);

impl Name {
    /// The longest name that every screen has room for.
    pub const MOST: usize = 40;

    /// Makes a name, or nothing if it is empty, too long, has a line break, or
    /// has a space at either end.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let length = text.chars().count();
        let is_name = (1..=Self::MOST).contains(&length)
            && text.trim() == text
            && !text.chars().any(char::is_control);
        is_name.then(|| Self(text.to_owned()))
    }
}

impl fmt::Display for Name {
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
