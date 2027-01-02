// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;

/// The language of a text, with a country where that matters, such as `en` or
/// `pt-BR`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Locale(String);

impl Locale {
    /// Checks the form of a code, and not that the language exists.
    #[must_use]
    pub fn new(code: &str) -> Option<Self> {
        let (language, country) = code
            .split_once('-')
            .map_or((code, None), |(language, country)| {
                (language, Some(country))
            });
        let is_language = (2..=3).contains(&language.len())
            && language.bytes().all(|byte| byte.is_ascii_lowercase());
        let is_country = country.is_none_or(|country| {
            country.len() == 2 && country.bytes().all(|byte| byte.is_ascii_uppercase())
        });
        (is_language && is_country).then(|| Self(code.to_owned()))
    }

    /// The language without the country, such as `pt`.
    #[must_use]
    pub fn language(&self) -> &str {
        let Self(code) = self;
        code.split_once('-').map_or(code, |(language, _)| language)
    }

    /// The language that most packages have.
    #[must_use]
    pub fn english() -> Self {
        Self("en".to_owned())
    }
}

impl fmt::Display for Locale {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::Locale;

    #[test]
    fn a_locale_is_a_language_and_maybe_a_country() {
        for code in ["en", "pt-BR", "yue"] {
            assert_eq!(Locale::new(code).unwrap().to_string(), code);
        }
        let languages = ["en", "pt-BR"].map(|code| Locale::new(code).unwrap());
        assert_eq!(languages.each_ref().map(Locale::language), ["en", "pt"]);
        for wrong in [
            "", "e", "EN", "pt-", "pt-br", "pt-BRA", "-BR", "pt-BR-x", "en1",
        ] {
            assert_eq!(Locale::new(wrong), None, "{wrong}");
        }
        assert_eq!(Locale::new("en"), Some(Locale::english()));
    }
}
