// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use app::{BadNews, BadPicture, Grammar, Problem, Reason, Rule, ValueType, WorldSummary};
use packages::Folders;

use crate::Output;
use crate::stage_texts::bad_stage;
use crate::texts::{TextError, Texts};

pub(crate) fn validate(texts: &Texts, folders: Vec<PathBuf>) -> Result<Output, TextError> {
    match app::validate(&Folders(folders)) {
        Ok(summary) => Ok(Output {
            text: good(texts, &summary)?,
            succeeded: true,
        }),
        Err(problems) => Ok(Output {
            text: bad(texts, &problems)?,
            succeeded: false,
        }),
    }
}

fn good(texts: &Texts, summary: &WorldSummary) -> Result<String, TextError> {
    let mut lines = Vec::new();
    for package in &summary.packages {
        let title = package.title.to_string();
        let version = package.version.to_string();
        let authors: Vec<String> = package.authors.iter().map(ToString::to_string).collect();
        let licence = package.licence.to_string();
        lines.extend([
            texts.text(
                "world-package",
                &[("title", title.into()), ("version", version.into())],
            )?,
            texts.text("world-authors", &[("authors", authors.join(", ").into())])?,
            texts.text("world-licence", &[("licence", licence.into())])?,
            String::new(),
        ]);
    }
    let size = [
        ("teams", summary.teams.into()),
        ("players", summary.players.into()),
        ("tournaments", summary.tournaments.into()),
    ];
    lines.push(texts.text("world-size", &size)?);
    lines.push(texts.text("world-good", &[])?);
    Ok(lines.join("\n"))
}

fn bad(texts: &Texts, problems: &[Problem]) -> Result<String, TextError> {
    let mut lines = problems
        .iter()
        .map(|problem| line(texts, problem))
        .collect::<Result<Vec<_>, _>>()?;
    let count = [("count", problems.len().into())];
    lines.extend([String::new(), texts.text("world-problems", &count)?]);
    Ok(lines.join("\n"))
}

/// Starts with `file:line:column`, which many terminals and editors can open.
fn line(texts: &Texts, problem: &Problem) -> Result<String, TextError> {
    let place = problem
        .place
        .map(|place| format!(":{}:{}", place.line, place.column));
    let field = problem.field.as_ref().map(|field| format!(" {field}:"));
    Ok(format!(
        "{}{}:{} {}",
        problem.file,
        place.unwrap_or_default(),
        field.unwrap_or_default(),
        reason(texts, &problem.reason)?
    ))
}

fn reason(texts: &Texts, reason: &Reason) -> Result<String, TextError> {
    let list = |known: &[String]| known.join(", ").into();
    match reason {
        Reason::Unreadable => texts.text("problem-unreadable", &[]),
        Reason::NotRon => texts.text("problem-not-ron", &[]),
        Reason::NoManifest => texts.text("problem-no-manifest", &[]),
        Reason::UnknownFormat(found) => {
            texts.text("problem-unknown-format", &[("found", (*found).into())])
        }
        Reason::RepeatedPackage(id) => {
            texts.text("problem-repeated-package", &[("id", id.as_str().into())])
        }
        Reason::MissingPackage(id) => {
            texts.text("problem-missing-package", &[("id", id.as_str().into())])
        }
        Reason::OldPackage { id, needed, found } => texts.text(
            "problem-old-package",
            &[
                ("id", id.as_str().into()),
                ("needed", needed.to_string().into()),
                ("found", found.to_string().into()),
            ],
        ),
        Reason::SameId { id, first } => texts.text(
            "problem-same-id",
            &[("id", id.as_str().into()), ("first", first.as_str().into())],
        ),
        Reason::Grammar(mistake) => grammar(texts, *mistake),
        Reason::WrongType(expected) => value_type(texts, *expected),
        Reason::NumberTooFar => texts.text("problem-number-too-far", &[]),
        Reason::UnknownField { found, known } => texts.text(
            "problem-unknown-field",
            &[("found", found.as_str().into()), ("known", list(known))],
        ),
        Reason::MissingField(field) => {
            texts.text("problem-missing-field", &[("field", field.as_str().into())])
        }
        Reason::Repeated(found) => {
            texts.text("problem-repeated", &[("found", found.as_str().into())])
        }
        Reason::UnknownOption { found, known } => texts.text(
            "problem-unknown-option",
            &[("found", found.as_str().into()), ("known", list(known))],
        ),
        Reason::NotAllowed { rule, found } => not_allowed(texts, *rule, found),
        Reason::NoSuchThing(id) => {
            texts.text("problem-no-such-thing", &[("id", id.as_str().into())])
        }
        Reason::Empty => texts.text("problem-empty", &[]),
        Reason::BadWeekdays => texts.text("problem-weekdays", &[]),
        Reason::Stage(reason) => bad_stage(texts, reason),
        Reason::Picture(problem) => bad_picture(texts, problem),
        Reason::News(problem) => bad_news(texts, problem),
        Reason::NoWeights => texts.text("problem-no-weights", &[]),
        Reason::NoStart => texts.text("problem-no-start", &[]),
        Reason::NoBackground => texts.text("problem-no-background", &[]),
    }
}

fn bad_news(texts: &Texts, problem: &BadNews) -> Result<String, TextError> {
    match problem {
        BadNews::OtherPortal {
            portal,
            kind,
            writes,
        } => texts.text(
            "problem-other-portal",
            &[
                ("portal", portal.as_str().into()),
                ("kind", kind.as_str().into()),
                ("writes", writes.join(", ").into()),
            ],
        ),
        BadNews::FactsWithoutMatch => texts.text("problem-facts-without-match", &[]),
        BadNews::TwoSubjects => texts.text("problem-two-subjects", &[]),
        BadNews::DetailForAny => texts.text("problem-detail-for-any", &[]),
        BadNews::UnknownSpeaker => texts.text("problem-unknown-speaker", &[]),
        BadNews::OtherMoment(fact) => {
            texts.text("problem-other-moment", &[("fact", fact.as_str().into())])
        }
        BadNews::NotInQuote => texts.text("problem-not-in-quote", &[]),
        BadNews::SameFact(fact) => {
            texts.text("problem-same-fact", &[("fact", fact.as_str().into())])
        }
        BadNews::NeverTogether(one, other) => texts.text(
            "problem-never-together",
            &[
                ("one", one.as_str().into()),
                ("other", other.as_str().into()),
            ],
        ),
        BadNews::MissingNames { names, language } => texts.text(
            "problem-missing-names",
            &[
                ("names", names.join(", ").into()),
                ("language", language.as_str().into()),
            ],
        ),
        BadNews::NoPart { portal, part } => texts.text(
            "problem-no-part",
            &[
                ("portal", portal.as_str().into()),
                ("part", part.as_str().into()),
            ],
        ),
        BadNews::NoPartAfterWin { portal, part } => texts.text(
            "problem-no-part-after-win",
            &[
                ("portal", portal.as_str().into()),
                ("part", part.as_str().into()),
            ],
        ),
        BadNews::NoSharedLanguage(portal) => texts.text(
            "problem-no-shared-language",
            &[("portal", portal.as_str().into())],
        ),
        BadNews::Paragraphs { most } => {
            texts.text("problem-paragraphs", &[("most", (*most).into())])
        }
    }
}

fn bad_picture(texts: &Texts, problem: &BadPicture) -> Result<String, TextError> {
    match problem {
        BadPicture::Missing(path) => {
            texts.text("problem-no-such-picture", &[("path", path.as_str().into())])
        }
        BadPicture::Unknown => texts.text("problem-not-a-picture", &[]),
        BadPicture::LogoNotSvg(path) => {
            texts.text("problem-logo-not-svg", &[("path", path.as_str().into())])
        }
        BadPicture::NotAScene(path) => {
            texts.text("problem-not-a-scene", &[("path", path.as_str().into())])
        }
        BadPicture::NotSquare { width, height } => texts.text(
            "problem-not-square",
            &[("width", (*width).into()), ("height", (*height).into())],
        ),
        BadPicture::Large { side, most } => texts.text(
            "problem-large-picture",
            &[("side", (*side).into()), ("most", (*most).into())],
        ),
        BadPicture::Heavy { most } => {
            texts.text("problem-big-picture", &[("most", (*most).into())])
        }
    }
}

fn grammar(texts: &Texts, mistake: Grammar) -> Result<String, TextError> {
    match mistake {
        Grammar::Comma => texts.text("problem-comma", &[]),
        Grammar::Quote => texts.text("problem-quote", &[]),
        Grammar::ExtraText => texts.text("problem-extra-text", &[]),
        Grammar::Other => texts.text("problem-grammar", &[]),
    }
}

fn value_type(texts: &Texts, expected: ValueType) -> Result<String, TextError> {
    match expected {
        ValueType::Number => texts.text("problem-number", &[]),
        ValueType::Text => texts.text("problem-text", &[]),
        ValueType::List => texts.text("problem-list", &[]),
        ValueType::Map => texts.text("problem-map", &[]),
        ValueType::Fields => texts.text("problem-fields", &[]),
    }
}

fn not_allowed(texts: &Texts, rule: Rule, found: &str) -> Result<String, TextError> {
    let value = ("found", found.into());
    match rule {
        Rule::Name { most } => texts.text("problem-name", &[("most", most.into())]),
        Rule::About { most } | Rule::Headline { most } | Rule::Paragraph { most } => {
            texts.text("problem-about", &[("most", most.into())])
        }
        Rule::Locale => texts.text("problem-locale", &[value]),
        Rule::Colour => texts.text("problem-colour", &[value]),
        Rule::PortalId => texts.text("problem-portal-id", &[value]),
        Rule::SceneId => texts.text("problem-scene-id", &[value]),
        Rule::StoryId => texts.text("problem-story-id", &[value]),
        Rule::StorylineId => texts.text("problem-storyline-id", &[value]),
        Rule::ExcerptId => texts.text("problem-excerpt-id", &[value]),
        Rule::QuoteId => texts.text("problem-quote-id", &[value]),
        Rule::Amount => texts.text("problem-amount", &[value]),
        Rule::Tag => texts.text("problem-tag", &[value]),
        Rule::Skill { least, most } => texts.text(
            "problem-skill",
            &[value, ("least", least.into()), ("most", most.into())],
        ),
        Rule::Count { least, most } => texts.text(
            "problem-count",
            &[value, ("least", least.into()), ("most", most.into())],
        ),
        Rule::BestOf { most } => texts.text("problem-best-of", &[value, ("most", most.into())]),
        Rule::TournamentId => texts.text("problem-tournament-id", &[value]),
        Rule::Key => texts.text("problem-key", &[value]),
        Rule::Date => texts.text("problem-date", &[value]),
        Rule::StartDates => texts.text("problem-start-dates", &[value]),
        Rule::Country => texts.text("problem-country", &[value]),
        Rule::Language => texts.text("problem-language", &[value]),
        Rule::RegionId => texts.text("problem-region-id", &[value]),
        Rule::BackgroundId => texts.text("problem-background-id", &[value]),
        Rule::TeamId => texts.text("problem-team-id", &[value]),
        Rule::RoleId => texts.text("problem-role-id", &[value]),
        Rule::PackageId => texts.text("problem-package-id", &[value]),
        Rule::PlayerId => texts.text("problem-player-id", &[value]),
        Rule::Version => texts.text("problem-version", &[value]),
    }
}

#[cfg(test)]
mod tests;
