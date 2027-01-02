// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Puts the words of an article together in one language.

use domain::{Gap, Keyed, Locale, Part, Pick, Story, Template, shared_language, takes_an};

use super::facts::{self, Facts, Filled, Shown};
use super::{ArticleCard, ArticleParagraph, NewsArchive, PortalSummary, Word};
use crate::{Article, ArticleContent, BrokenSave, KeptArticle, Svg, UsedExcerpt, UsedQuote};

/// The colours of a drawing for satire, which has no teams.
const SATIRE: [&str; 2] = ["#b4cf4a", "#e8b66b"];

/// The words of an article in the language that it is shown in.
pub(super) struct Telling {
    title: Vec<Word>,
    summary: Vec<Word>,
    pub(super) body: Vec<ArticleParagraph>,
    /// The match that it is about. Satire has none.
    about: Option<Facts>,
}

impl Telling {
    pub(super) fn read(
        save: &mut impl NewsArchive,
        article: &Article,
        language: &str,
    ) -> Result<Self, BrokenSave> {
        let wanted = Locale::new(language).unwrap_or_else(Locale::english);
        match &article.content {
            ArticleContent::Satire(story) => Ok(Self::satire(&save.story(story)?, &wanted)),
            ArticleContent::Match(article) => {
                let facts = Facts::of_match(save, &article.about)?;
                Self::of_excerpts(save, (facts, &article.excerpts), &wanted)
            }
            ArticleContent::Taunt(article) => {
                let facts = Facts::of_taunt(save, &article.about)?;
                Self::of_excerpts(save, (facts, &article.excerpts), &wanted)
            }
        }
    }

    /// Satire has no gaps, so its words are the same in every career.
    fn satire(story: &Story, wanted: &Locale) -> Self {
        let text = story.texts.get(story.language_for(wanted));
        let words = |template: &Template| words(template, Pick(0), |_| None, wanted);
        Self {
            title: text.map_or_else(Vec::new, |text| words(&text.headline)),
            summary: text.map_or_else(Vec::new, |text| words(&text.summary)),
            body: text.map_or_else(Vec::new, |text| {
                let body = text.body.iter().map(words);
                body.map(|words| ArticleParagraph { words, quote: None })
                    .collect()
            }),
            about: None,
        }
    }

    fn of_excerpts(
        save: &mut impl NewsArchive,
        (facts, all): (Facts, &[UsedExcerpt]),
        wanted: &Locale,
    ) -> Result<Self, BrokenSave> {
        let mut excerpts = Vec::new();
        for used in all {
            let values = facts::values(save, &used.values)?;
            let said = used.said.as_ref().map(|UsedQuote { id, pick }| {
                let texts = save.quote(id)?;
                Ok::<_, BrokenSave>((texts, Pick(*pick)))
            });
            let words = (save.excerpt(&used.id)?, Pick(used.pick));
            excerpts.push((words, said.transpose()?, values));
        }
        // Trash talk is nothing without its quotes.
        let needs_quotes = matches!(facts.shown, Shown::Rivals(_));
        let texts = excerpts.iter().flat_map(|(excerpt, said, _)| {
            let said = said.as_ref().filter(|_| needs_quotes);
            [excerpt].into_iter().chain(said)
        });
        let languages: Vec<Vec<&Locale>> = texts
            .map(|(texts, _)| texts.iter().map(|(language, _)| language).collect())
            .collect();
        let language = shared_language(&languages, wanted).unwrap_or(wanted);
        // The title and the summary come before the paragraphs.
        let mut parts = excerpts.iter().filter_map(|(excerpt, said, values)| {
            let fill = |gap: Gap| values.get(gap.as_str()).or_else(|| facts.get(gap));
            let tell = |(texts, pick): &(Keyed<Template, Locale>, Pick)| {
                let text = texts.get(language)?;
                Some(words(text, *pick, fill, language))
            };
            let quote = said.as_ref().map(tell);
            // Words before a quote are nothing without it.
            if quote == Some(None) {
                return None;
            }
            Some(ArticleParagraph {
                words: tell(excerpt).unwrap_or_default(),
                quote: quote.flatten(),
            })
        });
        let title = parts.next().map_or_else(Vec::new, |one| one.words);
        let summary = parts.next().map_or_else(Vec::new, |one| one.words);
        let body = parts.collect();
        Ok(Self {
            title,
            summary,
            body,
            about: Some(facts),
        })
    }

    pub(super) fn card(
        &self,
        save: &mut impl NewsArchive,
        KeptArticle { number, article }: &KeptArticle,
    ) -> Result<ArticleCard, BrokenSave> {
        let (name, logo) = save.portal(&article.portal)?;
        let plain = |words: &[Word]| words.iter().map(Word::text).collect();
        let scene = article.scene.as_ref();
        let drawing = scene.map(|scene| save.drawing(scene)).transpose()?;
        let about = self.about.as_ref();
        let (result, rivals) = match about.map(|facts| &facts.shown) {
            Some(Shown::Result(result)) => (Some(result.clone()), None),
            Some(Shown::Rivals(rivals)) => (None, Some(rivals.clone())),
            None => (None, None),
        };
        Ok(ArticleCard {
            number: *number,
            day: article.day.to_string(),
            portal: PortalSummary {
                name: name.to_string(),
                logo: logo.map(|Svg(text)| text),
            },
            headline: plain(&self.title),
            summary: plain(&self.summary),
            drawing: drawing.map(|drawing| self.paint(&drawing)),
            is_mirrored: about.is_some_and(|facts| facts.is_mirrored),
            result,
            rivals,
        })
    }

    /// Gives a drawing its two colours.
    fn paint(&self, Svg(drawing): &Svg) -> String {
        let satire = SATIRE.map(str::to_owned);
        let about = self.about.as_ref();
        let [first, second] = about.map_or(&satire, |facts| &facts.colours);
        drawing
            .replace("var(--a)", first)
            .replace("var(--b)", second)
    }
}

/// The words of a text, with every gap filled in.
fn words<'a>(
    template: &Template,
    mut pick: Pick,
    fill: impl Fn(Gap) -> Option<&'a Filled>,
    language: &Locale,
) -> Vec<Word> {
    let mut words: Vec<Word> = Vec::new();
    for part in template.parts() {
        let word = match part {
            Part::Text(text) => {
                let ends = words.last().is_some_and(Word::ends_a_sentence);
                let text = text.strip_prefix('.').filter(|_| ends).unwrap_or(text);
                Some(Word::Text(text.to_owned()))
            }
            Part::Gap(gap) => fill(*gap).map(|filled| filled.word(language)),
            Part::Form(forms, of) => fill(*of).map(|filled| {
                let form = forms.of(filled.gender(language));
                Word::Text(form.to_owned())
            }),
            Part::OneOf(same) => pick.take(same).map(|words| Word::Text(words.to_owned())),
        };
        let Some(word) = word.filter(|word| !word.text().is_empty()) else {
            continue;
        };
        if let (Word::Text(number), Some(Word::Text(before))) = (&word, words.last_mut())
            && language.language() == "en"
            && takes_an(number)
            && ends_with_a(before)
        {
            before.insert(before.len() - 1, 'n');
        }
        words.push(word);
    }
    words
}

/// Whether the last word is the article "a".
fn ends_with_a(text: &str) -> bool {
    let start = text.strip_suffix("a ").or_else(|| text.strip_suffix("A "));
    start.is_some_and(|start| !start.ends_with(char::is_alphanumeric))
}
