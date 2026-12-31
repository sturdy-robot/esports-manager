// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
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
    /// How people refer to them.
    pub pronouns: Pronouns,
    /// The country they represent.
    pub country: Country,
    /// The languages they speak. Sharing one helps two people work together.
    pub languages: BTreeMap<Language, LanguageLevel>,
}

impl Person {
    /// How old they are on a day. Someone born on 29 February turns a year older
    /// on 1 March in the other years.
    #[must_use]
    pub fn age_on(&self, day: Date) -> i16 {
        let is_before_birthday = (day.month(), day.day()) < (self.born.month(), self.born.day());
        day.year() - self.born.year() - i16::from(is_before_birthday)
    }
}

/// How people refer to someone. Only the words change, never what they can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Pronouns {
    /// "She" in English and "ela" in Portuguese.
    She,
    /// "He" in English and "ele" in Portuguese.
    He,
    /// "They" in English. Other languages avoid words with a gender where they can.
    #[default]
    They,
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

    /// The code as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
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

    /// The code as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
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
    use std::collections::BTreeMap;

    use jiff::civil::date;

    use super::{Country, Language, Person, Pronouns};
    use crate::Name;

    #[test]
    fn a_birthday_makes_someone_a_year_older() {
        let born = |year, month, day| Person {
            nickname: Name::new("Pavio").unwrap(),
            born: date(year, month, day),
            pronouns: Pronouns::He,
            country: Country::new("BR").unwrap(),
            languages: BTreeMap::new(),
        };
        let pavio = born(2006, 3, 14);
        assert_eq!(pavio.age_on(date(2027, 3, 13)), 20);
        assert_eq!(pavio.age_on(date(2027, 3, 14)), 21);
        assert_eq!(pavio.age_on(date(2027, 2, 28)), 20);
        assert_eq!(pavio.age_on(date(2027, 4, 1)), 21);
        assert_eq!(pavio.age_on(date(2006, 3, 14)), 0);

        let leap = born(2004, 2, 29);
        assert_eq!(leap.age_on(date(2027, 2, 28)), 22);
        assert_eq!(leap.age_on(date(2027, 3, 1)), 23);
        assert_eq!(leap.age_on(date(2028, 2, 29)), 24);
    }

    #[test]
    fn a_country_is_two_capital_letters() {
        assert_eq!(Country::new("BR").unwrap().as_str(), "BR");
        for wrong in ["", "B", "BRA", "br", "B1", "É"] {
            assert_eq!(Country::new(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_language_is_two_or_three_small_letters() {
        assert_eq!(Language::new("pt").unwrap().as_str(), "pt");
        assert!(Language::new("yue").is_some());
        for wrong in ["", "p", "PT", "pt-BR", "port", "p1"] {
            assert_eq!(Language::new(wrong), None, "{wrong}");
        }
    }
}
