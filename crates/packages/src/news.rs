// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Turns portals, scenes and stories into what the game uses.

use app::{BadNews, BadPicture, Problem, Reason, Svg};
use domain::{
    Fill, Keyed, Line, Locale, MatchEvent, NewsKind, NotKeyed, Occasion, Scene, StoryText, Template,
};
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
    } = portal;
    if writes.is_empty() {
        return Err(Reason::Empty);
    }
    let writes = writes.into_iter().map(kind).collect();
    let logo = convert::logo(logo, pictures)?;
    Ok((domain::Portal { name, writes }, logo))
}

/// What a scene is for, and its drawing. A drawing with a problem of its own
/// isn't there.
pub(crate) fn scene(
    scene: raw::Scene,
    pictures: &Pictures,
) -> Result<(Scene, Option<Svg>), Reason> {
    let raw::Scene {
        picture,
        kind: written_kind,
        event: written_event,
    } = scene;
    let kind = kind(written_kind);
    let scene = match written_event.map(event) {
        None => Scene::Of(kind),
        Some(event) if kind == NewsKind::Results => Scene::When(event),
        Some(_) => return Err(Reason::News(BadNews::EventWithoutMatch)),
    };
    let not_a_scene = || Reason::Picture(BadPicture::NotAScene(picture.clone()));
    let drawing = convert::shapes(&picture, pictures, not_a_scene)?;
    if drawing.as_ref().is_some_and(|Svg(text)| !is_wide(text)) {
        return Err(not_a_scene());
    }
    Ok((scene, drawing))
}

/// Whether a drawing says that it is twice as wide as it is high.
fn is_wide(text: &str) -> bool {
    let sides = |document: Document<'_>| {
        let written = document.root_element().attribute("viewBox")?;
        let numbers: Result<Vec<f64>, _> = written.split_whitespace().map(str::parse).collect();
        <[f64; 4]>::try_from(numbers.ok()?).ok()
    };
    // Whole numbers in every drawing so far, and never far from two to one.
    Document::parse(text)
        .ok()
        .and_then(sides)
        .is_some_and(|[_, _, width, height]| (width - 2.0 * height).abs() < 0.5)
}

/// Reads a story, or adds what is wrong with it to `problems`.
pub(crate) fn story(piece: Piece<'_>, problems: &mut Vec<Problem>) -> Option<domain::Story> {
    let raw::Story {
        portal: Checked(portal),
        when,
        harsh,
        text: Pairs(written),
    } = piece.read(problems)?;
    let is_harsh = harsh.unwrap_or_default();
    let when = match event_of(when) {
        Some(event) => Occasion::Match { event, is_harsh },
        None if is_harsh => {
            problems.push(piece.problem_in("harsh", Reason::News(BadNews::HarshSatire)));
            return None;
        }
        None => Occasion::Anytime,
    };
    let texts: Vec<(Locale, StoryText)> = written
        .into_iter()
        .map(|(Checked(locale), written)| {
            let reader = Words {
                piece,
                locale: &locale,
                allowed: when.fills(),
            };
            let text = reader.read(written, problems)?;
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
    Some(domain::Story {
        portal,
        when,
        texts: texts.ok()?,
    })
}

/// Reads the words of a story in one language.
struct Words<'a> {
    piece: Piece<'a>,
    locale: &'a Locale,
    allowed: &'static [Fill],
}

impl Words<'_> {
    fn read(&self, written: raw::StoryText, problems: &mut Vec<Problem>) -> Option<StoryText> {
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
        let headline = self.template("headline", &headline, problems);
        let summary = self.template("summary", &summary, problems);
        let body: Vec<Option<Template>> = body
            .into_iter()
            .map(|Checked(paragraph)| self.template("body", &paragraph, problems))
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

    fn template<const MOST: usize>(
        &self,
        field: &str,
        line: &Line<MOST>,
        problems: &mut Vec<Problem>,
    ) -> Option<Template> {
        Template::new(&line.to_string(), self.allowed)
            .map_err(|found| {
                let known = self.allowed.iter().map(ToString::to_string).collect();
                let reason = Reason::UnknownOption {
                    found: found.clone(),
                    known,
                };
                let field = self.field(field);
                problems.push(self.piece.first_with(&field, &found, reason));
            })
            .ok()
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

const fn event(event: raw::MatchEvent) -> MatchEvent {
    match event {
        raw::MatchEvent::Upset => MatchEvent::Upset,
        raw::MatchEvent::WinningStreak => MatchEvent::WinningStreak,
        raw::MatchEvent::LosingStreak => MatchEvent::LosingStreak,
        raw::MatchEvent::Leader => MatchEvent::Leader,
        raw::MatchEvent::Close => MatchEvent::Close,
        raw::MatchEvent::Sweep => MatchEvent::Sweep,
        raw::MatchEvent::Win => MatchEvent::Win,
    }
}

const fn event_of(when: raw::Occasion) -> Option<MatchEvent> {
    Some(match when {
        raw::Occasion::Upset => MatchEvent::Upset,
        raw::Occasion::WinningStreak => MatchEvent::WinningStreak,
        raw::Occasion::LosingStreak => MatchEvent::LosingStreak,
        raw::Occasion::Leader => MatchEvent::Leader,
        raw::Occasion::Close => MatchEvent::Close,
        raw::Occasion::Sweep => MatchEvent::Sweep,
        raw::Occasion::Win => MatchEvent::Win,
        raw::Occasion::Anytime => return None,
    })
}
