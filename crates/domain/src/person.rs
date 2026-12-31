// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use jiff::civil::Date;

use crate::Name;

/// Someone in the esports world, apart from what they are good at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    /// The name everyone knows them by.
    pub nickname: Name,
    /// The day they were born.
    pub born: Date,
    /// The country they represent.
    pub country: Country,
    /// The languages they speak. Sharing one helps two people work together.
    pub languages: BTreeMap<Language, LanguageLevel>,
}

/// A country, as its two-letter ISO 3166 code, such as `BR`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Country(String);

impl Country {
    /// Checks the form of a code, and not that the country exists.
    #[must_use]
    pub fn new(code: &str) -> Option<Self> {
        let is_code = code.len() == 2 && code.bytes().all(|byte| byte.is_ascii_uppercase());
        is_code.then(|| Self(code.to_owned()))
    }
}

/// A language, as its ISO 639 code, such as `pt`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Language(String);

impl Language {
    /// Checks the form of a code, and not that the language exists.
    #[must_use]
    pub fn new(code: &str) -> Option<Self> {
        let is_code =
            (2..=3).contains(&code.len()) && code.bytes().all(|byte| byte.is_ascii_lowercase());
        is_code.then(|| Self(code.to_owned()))
    }
}

/// How well someone speaks a language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LanguageLevel {
    /// A few words.
    VeryBasic,
    /// Enough for short calls.
    Basic,
    /// Enough for most conversations.
    Good,
    /// Everything, with little effort.
    Fluent,
    /// Their first language.
    Native,
}

#[cfg(test)]
mod tests {
    use super::{Country, Language};

    #[test]
    fn a_country_is_two_capital_letters() {
        assert!(Country::new("BR").is_some());
        for wrong in ["", "B", "BRA", "br", "B1", "É"] {
            assert_eq!(Country::new(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_language_is_two_or_three_small_letters() {
        assert!(Language::new("pt").is_some());
        assert!(Language::new("yue").is_some());
        for wrong in ["", "p", "PT", "pt-BR", "port", "p1"] {
            assert_eq!(Language::new(wrong), None, "{wrong}");
        }
    }
}
