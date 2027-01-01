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
    /// Its words in this language. Without them, in English, and without those,
    /// in the first language it has. A story always has one.
    #[must_use]
    pub fn text_in(&self, wanted: &Locale) -> Option<&StoryText> {
        self.texts
            .get(wanted)
            .or_else(|| self.texts.get(&Locale::english()))
            .or_else(|| self.texts.iter().next().map(|(_, text)| text))
    }
}

#[cfg(test)]
mod tests {
    use super::{Occasion, Story, StoryText, Template};
    use crate::{Keyed, Locale};

    fn locale(code: &str) -> Locale {
        Locale::new(code).unwrap()
    }

    /// A story whose headlines are the names of its languages.
    fn story(codes: &[&str]) -> Story {
        let text = |code: &&str| StoryText {
            headline: Template::new(code, &[]).unwrap(),
            summary: Template::new("x", &[]).unwrap(),
            body: Vec::new(),
        };
        let texts = codes.iter().map(|code| (locale(code), text(code)));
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
            story.text_in(&locale(wanted)).unwrap().headline.to_string()
        };
        assert_eq!(shown(&["ko", "en", "pt-BR"], "pt-BR"), "pt-BR");
        assert_eq!(shown(&["ko", "en"], "pt-BR"), "en");
        assert_eq!(shown(&["ko", "de"], "pt-BR"), "ko");
    }
}
