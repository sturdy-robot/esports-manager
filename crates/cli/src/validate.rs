// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use app::{BadPicture, Grammar, Problem, Reason, Rule, ValueType, WorldSummary};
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
        Reason::NoWeights => texts.text("problem-no-weights", &[]),
        Reason::NoStart => texts.text("problem-no-start", &[]),
        Reason::NoBackground => texts.text("problem-no-background", &[]),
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
        Rule::About { most } => texts.text("problem-about", &[("most", most.into())]),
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
mod tests {
    use app::{BadPicture, BadStage, Grammar, Key, Problem, Reason, Rule, Side, ValueType};

    use super::{bad, reason};
    use crate::{Language, Texts};

    const RULES: [Rule; 19] = [
        Rule::Name { most: 40 },
        Rule::About { most: 160 },
        Rule::Tag,
        Rule::Skill { least: 1, most: 99 },
        Rule::Count { least: 1, most: 64 },
        Rule::BestOf { most: 7 },
        Rule::TournamentId,
        Rule::Key,
        Rule::Date,
        Rule::StartDates,
        Rule::Country,
        Rule::Language,
        Rule::RegionId,
        Rule::BackgroundId,
        Rule::TeamId,
        Rule::RoleId,
        Rule::PackageId,
        Rule::PlayerId,
        Rule::Version,
    ];

    /// Every reason. A new one belongs here too, so that both languages show it.
    fn bad_pictures() -> [BadPicture; 6] {
        [
            BadPicture::Missing("a".to_owned()),
            BadPicture::Unknown,
            BadPicture::LogoNotSvg("a".to_owned()),
            BadPicture::NotSquare {
                width: 300,
                height: 200,
            },
            BadPicture::Large {
                side: 2000,
                most: 512,
            },
            BadPicture::Heavy { most: 100 },
        ]
    }

    fn bad_stages() -> [BadStage; 10] {
        let key = Key::new("x").unwrap();
        let side = Side::Winner(key.clone());
        [
            BadStage::TeamCount { found: 1, most: 64 },
            BadStage::NoSuchStage(key.clone()),
            BadStage::NoSuchPlaces {
                stage: key.clone(),
                most: 8,
            },
            BadStage::PlaceTwice {
                stage: key.clone(),
                place: 3,
            },
            BadStage::StartsOnFreeDay,
            BadStage::TooEarly {
                stage: key.clone(),
                ends: "2027-02-06".parse().unwrap(),
            },
            BadStage::NoSuchSide(side.clone()),
            BadStage::SideTwice(side.clone()),
            BadStage::SideUnused(side),
            BadStage::MatchTooEarly(key),
        ]
    }

    fn reasons() -> Vec<Reason> {
        let text = || "x".to_owned();
        let grammar = [
            Grammar::Comma,
            Grammar::Quote,
            Grammar::ExtraText,
            Grammar::Other,
        ];
        let types = [
            ValueType::Number,
            ValueType::Text,
            ValueType::List,
            ValueType::Map,
            ValueType::Fields,
        ];
        let not_allowed = |rule| Reason::NotAllowed {
            rule,
            found: text(),
        };
        let mut all = vec![
            Reason::Unreadable,
            Reason::NotRon,
            Reason::NoManifest,
            Reason::UnknownFormat(2),
            Reason::RepeatedPackage(text()),
            Reason::MissingPackage(text()),
            Reason::OldPackage {
                id: text(),
                needed: "1.2.0".parse().unwrap(),
                found: "1.0.0".parse().unwrap(),
            },
            Reason::SameId {
                id: text(),
                first: text(),
            },
            Reason::NumberTooFar,
            Reason::UnknownField {
                found: text(),
                known: vec![text()],
            },
            Reason::MissingField(text()),
            Reason::Repeated(text()),
            Reason::UnknownOption {
                found: text(),
                known: vec![text()],
            },
            Reason::NoSuchThing(text()),
            Reason::Empty,
            Reason::BadWeekdays,
            Reason::NoWeights,
            Reason::NoStart,
            Reason::NoBackground,
        ];
        all.extend(bad_stages().map(Reason::Stage));
        all.extend(bad_pictures().map(Reason::Picture));
        all.extend(grammar.map(Reason::Grammar));
        all.extend(types.map(Reason::WrongType));
        all.extend(RULES.map(not_allowed));
        all
    }

    #[test]
    fn every_reason_has_its_own_text_in_every_language() {
        for language in [Language::En, Language::PtBr] {
            let texts = Texts::load(language).unwrap();
            let mut shown: Vec<String> = reasons()
                .iter()
                .map(|found| reason(&texts, found).unwrap())
                .collect();
            let count = shown.len();
            shown.sort();
            shown.dedup();
            assert_eq!(shown.len(), count, "{language:?}");
        }
    }

    #[test]
    fn the_count_of_problems_is_in_the_right_number() {
        let texts = Texts::load(Language::En).unwrap();
        let problem = Problem {
            file: "a".to_owned(),
            place: None,
            field: None,
            reason: Reason::NotRon,
        };
        let one = bad(&texts, std::slice::from_ref(&problem)).unwrap();
        assert!(one.starts_with("a: The game"), "{one}");
        assert!(one.ends_with("1 problem found."), "{one}");
        let two = bad(&texts, &[problem.clone(), problem]).unwrap();
        assert!(two.ends_with("2 problems found."), "{two}");
    }
}
