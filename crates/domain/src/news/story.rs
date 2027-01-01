// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{Keyed, Line, Locale};

use super::{Occasion, PortalId, Template};

/// The longest headline.
pub type Headline = Line<100>;

/// The longest paragraph of an article.
pub type Paragraph = Line<500>;

/// Something that a portal tells when its occasion comes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Story {
    /// Who tells it.
    pub portal: PortalId,
    /// When it fits.
    pub when: Occasion,
    /// Its words, in each language that it has. The first one comes first.
    pub texts: Keyed<StoryText, Locale>,
}

/// A story in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryText {
    /// The biggest words.
    pub headline: Template,
    /// What comes under it in a list.
    pub summary: Template,
    /// The article, one paragraph after the other.
    pub body: Vec<Template>,
}

impl StoryText {
    /// The most paragraphs of an article.
    pub const MOST_PARAGRAPHS: usize = 5;
}

impl Story {
    /// The language to tell it in for someone who wants this one. Without it,
    /// that is English, and without that, the first language it has.
    #[must_use]
    pub fn language_for<'a>(&'a self, wanted: &'a Locale) -> &'a Locale {
        let languages = || self.texts.iter().map(|(language, _)| language);
        languages()
            .find(|language| *language == wanted)
            .or_else(|| languages().find(|language| **language == Locale::english()))
            .or_else(|| languages().next())
            // A story always has a language.
            .unwrap_or(wanted)
    }
}

#[cfg(test)]
mod tests {
    use super::{Occasion, Story, StoryText, Template};
    use crate::{Keyed, Locale};

    fn locale(code: &str) -> Locale {
        Locale::new(code).unwrap()
    }

    fn story(codes: &[&str]) -> Story {
        let text = || StoryText {
            headline: Template::new("x", &[]).unwrap(),
            summary: Template::new("x", &[]).unwrap(),
            body: Vec::new(),
        };
        let texts = codes.iter().map(|code| (locale(code), text()));
        Story {
            portal: "portal:menos".parse().unwrap(),
            when: Occasion::Anytime,
            texts: Keyed::new(texts.collect()).unwrap(),
        }
    }

    // spec: NEWS-016
    #[test]
    fn a_story_falls_back_to_a_language_it_has() {
        let shown = |codes: &[&str], wanted: &str| {
            let story = story(codes);
            story.language_for(&locale(wanted)).to_string()
        };
        assert_eq!(shown(&["ko", "en", "pt-BR"], "pt-BR"), "pt-BR");
        assert_eq!(shown(&["ko", "en"], "pt-BR"), "en");
        assert_eq!(shown(&["ko", "de"], "pt-BR"), "ko");
    }
}
