// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Turns storylines and excerpts into what the game uses.

use app::{BadNews, NewsFact, Problem, Reason, Rule};
use domain::{
    BadStoryline, Excerpt, Gap, Line, Locale, Place, RegionSide, Size, Storyline, Subject,
    Template, check_together,
};

use super::{Words, in_each_language, unknown_gap};
use crate::checked::{Checked, WrittenFact};
use crate::piece::Piece;
use crate::raw::news as raw;

/// Longer than any text with all of its alternatives.
type Written = Line<4000>;

/// Facts that have to be true together. Without any, everything fits.
pub(super) fn facts(written: Option<Vec<WrittenFact>>) -> Result<Vec<NewsFact>, Reason> {
    let Some(written) = written else {
        return Ok(Vec::new());
    };
    let facts: Vec<NewsFact> = written.into_iter().map(|WrittenFact(fact)| fact).collect();
    check_together(&facts).map_err(|wrong| wrong_facts(&wrong))?;
    Ok(facts)
}

fn wrong_facts(wrong: &BadStoryline<NewsFact>) -> Reason {
    match wrong {
        BadStoryline::NoFacts => Reason::Empty,
        BadStoryline::Twice(fact) => Reason::News(BadNews::SameFact(fact.to_string())),
        BadStoryline::Never(one, other) => {
            Reason::News(BadNews::NeverTogether(one.to_string(), other.to_string()))
        }
    }
}

pub(crate) fn storyline(storyline: raw::Storyline) -> Result<Storyline<NewsFact>, Reason> {
    let raw::Storyline {
        size,
        facts,
        before,
    } = storyline;
    let size = match size {
        raw::Size::Small => Size::Small,
        raw::Size::Big => Size::Big,
        raw::Size::Huge => Size::Huge,
        raw::Size::Historic => Size::Historic,
    };
    let facts = facts.into_iter().map(|WrittenFact(fact)| fact).collect();
    let before = before.unwrap_or_default().into_iter();
    let before = before.map(|Checked(id)| id).collect();
    Storyline::new(size, facts, before).map_err(|wrong| wrong_facts(&wrong))
}

/// Reads an excerpt, or adds what is wrong with it to `problems`. What one about a
/// storyline can name is only known once the storyline is.
pub(crate) fn excerpt(piece: Piece<'_>, problems: &mut Vec<Problem>) -> Option<Excerpt<NewsFact>> {
    let raw::Excerpt {
        portal: Checked(portal),
        part,
        storyline,
        when,
        unless,
        side,
        harsh,
        text,
    } = piece.read(problems)?;
    let place = match part {
        raw::Part::Title => Place::Title,
        raw::Part::Summary => Place::Summary,
        raw::Part::Result => Place::Result,
        raw::Part::Detail => Place::Detail,
        raw::Part::WinnerSays => Place::WinnerSays,
        raw::Part::LoserSays => Place::LoserSays,
        raw::Part::Next => Place::Next,
    };
    let subject = subject(storyline, when, place);
    let subject = subject.map_err(|(field, reason)| problems.push(piece.problem_in(field, reason)));
    let subject = subject.ok()?;
    let rule = domain::Rule {
        portal,
        place,
        unless: unless.into_iter().flatten().map(|fact| fact.0).collect(),
        side: side.map(|side| match side {
            raw::Side::Won => RegionSide::Won,
            raw::Side::Lost => RegionSide::Lost,
        }),
        is_harsh: harsh.unwrap_or_default(),
        subject,
    };
    let allowed = match &rule.subject {
        Subject::Any => gaps(&[], place),
        Subject::Facts(facts) => gaps(facts, place),
        Subject::Storyline(_) => NewsFact::every_gap(),
    };
    let texts = in_each_language(piece, text, problems, |locale, written, problems| {
        let words = Words {
            piece,
            locale,
            allowed: &allowed,
        };
        let text = words.excerpt(&written, place, problems)?;
        let missing = missing(&text, rule.must_name());
        if missing.is_empty() {
            return Some(text);
        }
        let reason = Reason::News(BadNews::MissingNames {
            names: missing.iter().map(ToString::to_string).collect(),
            language: locale.to_string(),
        });
        problems.push(piece.problem_in(&format!("text.{locale}"), reason));
        None
    });
    Some(Excerpt {
        rule,
        texts: texts?,
    })
}

/// What the game can fill in for these facts in this part of an article.
fn gaps(facts: &[NewsFact], place: Place) -> Vec<Gap> {
    if place.introduces() {
        NewsFact::gaps_before_quote(facts)
    } else {
        NewsFact::gaps_of(facts)
    }
}

/// What an excerpt is about, or the field that is wrong and why.
fn subject(
    storyline: Option<Checked<domain::StorylineId>>,
    when: Option<Vec<WrittenFact>>,
    place: Place,
) -> Result<Subject<NewsFact>, (&'static str, Reason)> {
    let wrong = |field, problem| Err((field, Reason::News(problem)));
    match (storyline, when) {
        (Some(_), Some(_)) => wrong("when", BadNews::TwoSubjects),
        (None, None) if place == Place::Detail => wrong("part", BadNews::DetailForAny),
        (None, None) => Ok(Subject::Any),
        (Some(Checked(storyline)), None) => Ok(Subject::Storyline(storyline)),
        (None, when) => facts(when)
            .map(Subject::Facts)
            .map_err(|reason| ("when", reason)),
    }
}

fn missing(text: &Template, needed: &[Gap]) -> Vec<Gap> {
    let has = |gap: &Gap| text.gaps().any(|own| own == *gap);
    needed.iter().copied().filter(|gap| !has(gap)).collect()
}

/// Reports what an excerpt about a storyline names and the storyline doesn't have.
pub(super) fn check_gaps(
    excerpt: &Excerpt<NewsFact>,
    storyline: &Storyline<NewsFact>,
    piece: Piece<'_>,
) -> Vec<Problem> {
    let allowed = gaps(storyline.facts(), excerpt.rule.place);
    let mut problems = Vec::new();
    for (locale, text) in excerpt.texts.iter() {
        let unknown = text.gaps().find(|gap| !allowed.contains(gap));
        problems.extend(unknown.map(|gap| {
            let field = format!("text.{locale}");
            let name = format!("${}", gap.as_str());
            piece.problem_at(
                &field,
                (&name, &name),
                unknown_gap(gap.to_string(), &allowed),
            )
        }));
    }
    problems
}

impl Words<'_> {
    fn excerpt(&self, text: &str, place: Place, problems: &mut Vec<Problem>) -> Option<Template> {
        let most = place.most();
        let rule = match place {
            Place::Title => Rule::Headline { most },
            Place::Summary | Place::WinnerSays | Place::LoserSays => Rule::About { most },
            Place::Result | Place::Detail | Place::Next => Rule::Paragraph { most },
        };
        self.short(text, (rule, most), problems)
    }

    /// A text with at most this many characters, whatever the game picks.
    pub(super) fn short(
        &self,
        text: &str,
        (rule, most): (Rule, usize),
        problems: &mut Vec<Problem>,
    ) -> Option<Template> {
        let field = format!("text.{}", self.locale);
        let template = self.template(&field, text, problems)?;
        if Written::new(text).is_some() && template.longest() <= most {
            return Some(template);
        }
        let found = text.to_owned();
        problems.push(
            self.piece
                .problem_in(&field, Reason::NotAllowed { rule, found }),
        );
        None
    }
}

/// Every language of an excerpt.
pub(super) fn languages(excerpt: &Excerpt<NewsFact>) -> Vec<&Locale> {
    excerpt.texts.iter().map(|(locale, _)| locale).collect()
}
