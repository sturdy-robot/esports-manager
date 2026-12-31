// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Turns the text of a file into a value, or into the problem that stopped it.

use app::{Grammar, Place, Problem, Reason, ValueType};
use ron::Options;
use ron::de::Deserializer;
use ron::error::{Error, SpannedError};
use ron::extensions::Extensions;
use serde::de::DeserializeOwned;

use crate::checked;
use crate::files::SourceFile;

/// Reads a file, or adds what is wrong with it to `problems`.
pub(crate) fn parse<T: DeserializeOwned>(
    file: &SourceFile,
    problems: &mut Vec<Problem>,
) -> Option<T> {
    match read(&file.text) {
        Ok(value) => Some(value),
        Err(Mistake {
            place,
            field,
            reason,
        }) => {
            problems.push(Problem {
                file: file.path.clone(),
                place: Some(place),
                field,
                reason,
            });
            None
        }
    }
}

/// What stopped a file, before anyone says which file it was.
struct Mistake {
    place: Place,
    field: Option<String>,
    reason: Reason,
}

impl Mistake {
    fn new(field: Option<String>, error: SpannedError) -> Self {
        Self {
            place: Place {
                line: error.span.start.line,
                column: error.span.start.col,
            },
            field,
            reason: reason(error.code),
        }
    }
}

fn read<T: DeserializeOwned>(text: &str) -> Result<T, Mistake> {
    // Modders write `team: "x"` and not `team: Some("x")` (ADR 0003).
    let options = Options::default().with_default_extension(Extensions::IMPLICIT_SOME);
    let mut reader = Deserializer::from_str_with_options(text, &options)
        .map_err(|error| Mistake::new(None, error))?;
    let value = serde_path_to_error::deserialize(&mut reader).map_err(|error| {
        let field = field(&error.path().to_string());
        Mistake::new(field, reader.span_error(error.into_inner()))
    })?;
    reader
        .end()
        .map_err(|error| Mistake::new(None, reader.span_error(error)))?;
    Ok(value)
}

/// The path is `.` for the whole file, and has a `?` where a field is broken.
fn field(path: &str) -> Option<String> {
    (path != "." && !path.contains('?')).then(|| path.to_owned())
}

// RON has many more errors. They all mean that the text isn't RON.
#[allow(clippy::wildcard_enum_match_arm)]
fn reason(error: Error) -> Reason {
    let owned = |known: &[&str]| known.iter().map(|name| (*name).to_owned()).collect();
    match error {
        Error::NoSuchStructField {
            expected, found, ..
        } => Reason::UnknownField {
            found,
            known: owned(expected),
        },
        Error::NoSuchEnumVariant {
            expected, found, ..
        } => Reason::UnknownOption {
            found,
            known: owned(expected),
        },
        Error::MissingStructField { field, .. } => Reason::MissingField(field.to_owned()),
        Error::DuplicateStructField { field, .. } => Reason::Repeated(field.to_owned()),
        Error::InvalidValueForType { expected, found } => checked::reason(&expected, found),
        Error::IntegerOutOfBounds => Reason::NumberTooFar,
        Error::ExpectedInteger => Reason::WrongType(ValueType::Number),
        Error::ExpectedString => Reason::WrongType(ValueType::Text),
        Error::ExpectedArray => Reason::WrongType(ValueType::List),
        Error::ExpectedMap => Reason::WrongType(ValueType::Map),
        Error::ExpectedStructLike | Error::ExpectedNamedStructLike(_) => {
            Reason::WrongType(ValueType::Fields)
        }
        Error::ExpectedComma => Reason::Grammar(Grammar::Comma),
        Error::ExpectedStringEnd => Reason::Grammar(Grammar::Quote),
        Error::TrailingCharacters => Reason::Grammar(Grammar::ExtraText),
        _ => Reason::Grammar(Grammar::Other),
    }
}
