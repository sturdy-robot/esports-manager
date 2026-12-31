// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use clap::ValueEnum;
use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use thiserror::Error;
use unic_langid::{LanguageIdentifier, LanguageIdentifierError};

/// A language the game ships with.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Language {
    /// English.
    #[value(name = "en")]
    En,
    /// Brazilian Portuguese.
    #[value(name = "pt-BR")]
    PtBr,
}

impl Language {
    const fn tag(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::PtBr => "pt-BR",
        }
    }

    const fn source(self) -> &'static str {
        match self {
            Self::En => include_str!("../../../locales/en/main.ftl"),
            Self::PtBr => include_str!("../../../locales/pt-BR/main.ftl"),
        }
    }
}

/// Why a text could not be shown.
#[derive(Debug, Error)]
pub enum TextError {
    /// The language tag is not valid.
    #[error("invalid language tag: {0}")]
    Tag(#[from] LanguageIdentifierError),
    /// The language file has a syntax error or repeats a message.
    #[error("the text file for {0} is broken")]
    Broken(&'static str),
    /// No message has this id, or a value it needs is missing.
    #[error("message {0} can't be shown")]
    Message(String),
}

/// The messages of one language.
pub(crate) struct Texts(FluentBundle<FluentResource>);

impl Texts {
    pub(crate) fn load(language: Language) -> Result<Self, TextError> {
        let tag: LanguageIdentifier = language.tag().parse()?;
        let broken = || TextError::Broken(language.tag());
        let resource =
            FluentResource::try_new(language.source().to_owned()).map_err(|_| broken())?;
        let mut bundle = FluentBundle::new(vec![tag]);
        // Terminals show the invisible direction marks as stray characters.
        bundle.set_use_isolating(false);
        bundle.add_resource(resource).map_err(|_| broken())?;
        Ok(Self(bundle))
    }

    pub(crate) fn text(
        &self,
        id: &str,
        values: &[(&str, FluentValue<'_>)],
    ) -> Result<String, TextError> {
        let missing = || TextError::Message(id.to_owned());
        let pattern = self
            .0
            .get_message(id)
            .and_then(|message| message.value())
            .ok_or_else(missing)?;
        let arguments: FluentArgs = values.iter().cloned().collect();
        let mut errors = Vec::new();
        let text = self
            .0
            .format_pattern(pattern, Some(&arguments), &mut errors);
        if errors.is_empty() {
            Ok(text.into_owned())
        } else {
            Err(missing())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Language, Texts};

    /// The tag picks the plural rules, so a wrong one breaks sentences.
    #[test]
    fn each_language_uses_its_own_tag() {
        let tag = |language| Texts::load(language).unwrap().0.locales[0].to_string();
        assert_eq!(tag(Language::En), "en");
        assert_eq!(tag(Language::PtBr), "pt-BR");
    }

    #[test]
    fn refuses_an_unknown_message() {
        let texts = Texts::load(Language::En).unwrap();
        assert!(texts.text("no-such-message", &[]).is_err());
    }

    #[test]
    fn refuses_a_message_without_its_value() {
        let texts = Texts::load(Language::En).unwrap();
        assert!(texts.text("app-version", &[]).is_err());
    }
}
