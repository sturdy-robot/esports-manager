// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use crate::Locale;

/// The gender that a name has as a word. Articles and adjectives follow it, as
/// in "a FURADA" and "o Refluxo".
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum WordGender {
    /// "O" in Portuguese, "der" in German.
    #[default]
    Masculine,
    /// "A" in Portuguese, "die" in German.
    Feminine,
    /// "Das" in German. Portuguese has none.
    Neuter,
}

/// The gender of one name, in each language where it matters.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WordGenders(BTreeMap<Locale, WordGender>);

impl WordGenders {
    /// The gender in this language, or the first one if nobody said.
    #[must_use]
    pub fn in_language(&self, language: &Locale) -> WordGender {
        self.0.get(language).copied().unwrap_or_default()
    }

    /// Every language that has one, in order.
    pub fn iter(&self) -> impl Iterator<Item = (&Locale, WordGender)> {
        self.0.iter().map(|(language, gender)| (language, *gender))
    }
}

impl FromIterator<(Locale, WordGender)> for WordGenders {
    fn from_iter<I: IntoIterator<Item = (Locale, WordGender)>>(genders: I) -> Self {
        Self(genders.into_iter().collect())
    }
}

/// A word with a form for each gender, such as `do` and `da`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Forms {
    masculine: String,
    feminine: String,
    neuter: Option<String>,
}

impl Forms {
    /// Reads two or three forms, such as `do|da` or `der|die|das`. Gives nothing
    /// if there are more or fewer, or if one is empty.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let forms: Vec<&str> = text.split('|').collect();
        if forms
            .iter()
            .any(|form| form.trim() != *form || form.is_empty())
        {
            return None;
        }
        let (masculine, feminine, neuter) = match forms[..] {
            [masculine, feminine] => (masculine, feminine, None),
            [masculine, feminine, neuter] => (masculine, feminine, Some(neuter)),
            _ => return None,
        };
        Some(Self {
            masculine: masculine.to_owned(),
            feminine: feminine.to_owned(),
            neuter: neuter.map(str::to_owned),
        })
    }

    /// How many characters the longest form has.
    #[must_use]
    pub fn longest(&self) -> usize {
        let forms = [
            Some(&self.masculine),
            Some(&self.feminine),
            self.neuter.as_ref(),
        ];
        let lengths = forms.into_iter().flatten().map(|form| form.chars().count());
        lengths.max().unwrap_or(0)
    }

    /// The form for a gender. Without a neuter form, that is the masculine one.
    #[must_use]
    pub fn of(&self, gender: WordGender) -> &str {
        match gender {
            WordGender::Masculine => &self.masculine,
            WordGender::Feminine => &self.feminine,
            WordGender::Neuter => self.neuter.as_ref().unwrap_or(&self.masculine),
        }
    }
}

/// As it was written.
impl std::fmt::Display for Forms {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}|{}", self.masculine, self.feminine)?;
        self.neuter
            .iter()
            .try_for_each(|neuter| write!(formatter, "|{neuter}"))
    }
}

/// Whether an English text says "an" before this number, such as "an 8" and "an
/// 11,000". Its groups can have commas, and more can follow.
#[must_use]
pub fn takes_an(number: &str) -> bool {
    let is_digit = |letter: char| letter.is_ascii_digit();
    let first = number.split(|letter| !is_digit(letter)).next();
    first.is_some_and(|first| first.starts_with('8') || ["11", "18"].contains(&first))
}

#[cfg(test)]
mod tests {
    use super::{Forms, WordGender, WordGenders, takes_an};
    use crate::Locale;

    #[test]
    fn a_name_has_a_gender_in_each_language() {
        let locale = |code| Locale::new(code).unwrap();
        let genders: WordGenders = [
            (locale("pt-BR"), WordGender::Feminine),
            (locale("de"), WordGender::Neuter),
        ]
        .into_iter()
        .collect();
        assert_eq!(genders.in_language(&locale("pt-BR")), WordGender::Feminine);
        assert_eq!(genders.in_language(&locale("de")), WordGender::Neuter);
        assert_eq!(genders.in_language(&locale("es")), WordGender::Masculine);
        assert_eq!(genders.iter().count(), 2);
    }

    #[test]
    fn a_number_is_read_aloud() {
        for an in [
            "8",
            "8th",
            "8,000",
            "80",
            "800,000",
            "11",
            "11,000",
            "18\u{2013}2",
        ] {
            assert!(takes_an(an), "{an}");
        }
        for a in ["", "1", "7", "10", "17", "110", "118", "1,800", "x8"] {
            assert!(!takes_an(a), "{a}");
        }
    }

    #[test]
    fn a_word_has_a_form_for_each_gender() {
        let all = [
            WordGender::Masculine,
            WordGender::Feminine,
            WordGender::Neuter,
        ];
        let cases = [
            ("do|da", ["do", "da", "do"]),
            ("der|die|das", ["der", "die", "das"]),
            ("junto do|junto da", ["junto do", "junto da", "junto do"]),
        ];
        for (text, shown) in cases {
            let forms = Forms::new(text).unwrap();
            assert_eq!(all.map(|gender| forms.of(gender)), shown);
            assert_eq!(forms.to_string(), text);
        }
        for wrong in ["", "do", "do|", "|da", "do | da", "a|b|c|d"] {
            assert_eq!(Forms::new(wrong), None, "{wrong}");
        }
    }
}
