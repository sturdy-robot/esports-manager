// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Turns the parts of the news into what the game uses.

pub(crate) mod entries;
pub(crate) mod excerpt;
mod quote;

use app::{BadNews, BadPicture, NewsFact, Problem, Reason, Svg};
use domain::{Gap, Keyed, Locale, NewsKind, NotKeyed, Scene, StoryText, Template};
use roxmltree::Document;

use crate::checked::{Checked, Pairs};
use crate::convert;
use crate::picture::Pictures;
use crate::piece::Piece;
use crate::raw::news as raw;

/// A portal, and its logo if it has one.
pub(crate) fn portal(
    portal: raw::Portal,
    pictures: &Pictures,
) -> Result<(domain::Portal, Option<Svg>), Reason> {
    let raw::Portal {
        name: Checked(name),
        logo,
        writes,
        region,
    } = portal;
    if writes.is_empty() {
        return Err(Reason::Empty);
    }
    let writes = writes.into_iter().map(kind).collect();
    let logo = convert::logo(logo, pictures)?;
    let portal = domain::Portal {
        name,
        writes,
        region: region.map(|Checked(region)| region),
    };
    Ok((portal, logo))
}

/// What a scene is for, and its drawing. A drawing with a problem of its own
/// isn't there.
pub(crate) fn scene(
    scene: raw::Scene,
    pictures: &Pictures,
) -> Result<(Scene<NewsFact>, Option<Svg>), Reason> {
    let raw::Scene {
        picture,
        kind: written_kind,
        when,
    } = scene;
    let kind = kind(written_kind);
    let when = excerpt::facts(when)?;
    if let Some((_, reason)) = excerpt::other_moment(&when, &[], false) {
        return Err(reason);
    }
    if !when.is_empty() && kind != NewsKind::Results {
        return Err(Reason::News(BadNews::FactsWithoutMatch));
    }
    let not_a_scene = || Reason::Picture(BadPicture::NotAScene(picture.clone()));
    let drawing = convert::shapes(&picture, pictures, not_a_scene)?;
    if drawing.as_ref().is_some_and(|Svg(text)| !is_wide(text)) {
        return Err(not_a_scene());
    }
    Ok((Scene { kind, when }, drawing))
}

/// Whether a drawing says that it is twice as wide as it is high.
fn is_wide(text: &str) -> bool {
    let sides = |document: Document<'_>| {
        let written = document.root_element().attribute("viewBox")?;
        let numbers: Result<Vec<f64>, _> = written.split_whitespace().map(str::parse).collect();
        <[f64; 4]>::try_from(numbers.ok()?).ok()
    };
    Document::parse(text)
        .ok()
        .and_then(sides)
        .is_some_and(|[_, _, width, height]| width.total_cmp(&(2.0 * height)).is_eq())
}

/// Reads a story, or adds what is wrong with it to `problems`.
pub(crate) fn story(piece: Piece<'_>, problems: &mut Vec<Problem>) -> Option<domain::Story> {
    let raw::Story {
        portal: Checked(portal),
        text,
    } = piece.read(problems)?;
    let texts = in_each_language(piece, text, problems, |locale, written, problems| {
        let words = Words {
            piece,
            locale,
            // Nothing from the game is in it.
            allowed: &[],
        };
        words.story(written, problems)
    });
    Some(domain::Story {
        portal,
        texts: texts?,
    })
}

/// Reads a text in each of its languages.
fn in_each_language<Raw, T>(
    piece: Piece<'_>,
    Pairs(written): Pairs<Checked<Locale>, Raw>,
    problems: &mut Vec<Problem>,
    read: impl Fn(&Locale, Raw, &mut Vec<Problem>) -> Option<T>,
) -> Option<Keyed<T, Locale>> {
    let texts: Vec<(Locale, T)> = written
        .into_iter()
        .map(|(Checked(locale), written)| {
            let text = read(&locale, written, problems)?;
            Some((locale, text))
        })
        .collect::<Option<_>>()?;
    let texts = Keyed::new(texts).map_err(|wrong| {
        let reason = match wrong {
            NotKeyed::Empty => Reason::Empty,
            NotKeyed::Repeated(locale) => Reason::Repeated(locale.to_string()),
        };
        problems.push(piece.problem_in("text", reason));
    });
    texts.ok()
}

/// What a text in one language can have.
struct Words<'a> {
    piece: Piece<'a>,
    locale: &'a Locale,
    allowed: &'a [Gap],
}

impl Words<'_> {
    fn story(&self, written: raw::StoryText, problems: &mut Vec<Problem>) -> Option<StoryText> {
        let raw::StoryText {
            headline: Checked(headline),
            summary: Checked(summary),
            body,
        } = written;
        if !(1..=StoryText::MOST_PARAGRAPHS).contains(&body.len()) {
            let most = StoryText::MOST_PARAGRAPHS;
            let reason = Reason::News(BadNews::Paragraphs { most });
            problems.push(self.piece.problem_in(&self.field("body"), reason));
            return None;
        }
        let headline = self.template(&self.field("headline"), &headline.to_string(), problems);
        let summary = self.template(&self.field("summary"), &summary.to_string(), problems);
        let body: Vec<Option<Template>> = body
            .into_iter()
            .map(|Checked(paragraph)| {
                self.template(&self.field("body"), &paragraph.to_string(), problems)
            })
            .collect();
        Some(StoryText {
            headline: headline?,
            summary: summary?,
            body: body.into_iter().collect::<Option<_>>()?,
        })
    }

    fn field(&self, name: &str) -> String {
        format!("text.{}.{name}", self.locale)
    }

    fn template(&self, field: &str, text: &str, problems: &mut Vec<Problem>) -> Option<Template> {
        Template::new(text, self.allowed)
            .map_err(|found| {
                let reason = unknown_gap(found.clone(), self.allowed);
                problems.push(self.piece.problem_at(field, (text, &found), reason));
            })
            .ok()
    }
}

/// Says that a text has something that the game can't fill in, and what it can.
fn unknown_gap(found: String, allowed: &[Gap]) -> Reason {
    Reason::UnknownOption {
        found,
        known: allowed.iter().map(ToString::to_string).collect(),
    }
}

const fn kind(kind: raw::NewsKind) -> NewsKind {
    match kind {
        raw::NewsKind::Results => NewsKind::Results,
        raw::NewsKind::Transfers => NewsKind::Transfers,
        raw::NewsKind::Rumours => NewsKind::Rumours,
        raw::NewsKind::Patches => NewsKind::Patches,
        raw::NewsKind::Awards => NewsKind::Awards,
        raw::NewsKind::Interviews => NewsKind::Interviews,
        raw::NewsKind::Satire => NewsKind::Satire,
        raw::NewsKind::Community => NewsKind::Community,
    }
}
