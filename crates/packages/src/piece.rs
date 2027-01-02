// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Part of a file that remembers where it is.
//!
//! RON gives the text of each thing in a file before anyone reads it. Reading
//! them one by one lets each show its own mistake.

use app::{Place, Problem, Reason};
use ron::value::RawValue;
use serde::Deserialize;

use crate::files::SourceFile;
use crate::parse::{self, Mistake};

#[derive(Debug, Clone, Copy)]
pub(crate) struct Piece<'a> {
    file: &'a SourceFile,
    text: &'a str,
    /// The bytes before it in the file.
    start: usize,
}

impl<'a> Piece<'a> {
    pub(crate) fn whole(file: &'a SourceFile) -> Self {
        Self {
            file,
            text: &file.text,
            start: 0,
        }
    }

    /// A value that RON found in the same file.
    pub(crate) fn part(self, value: &'a RawValue) -> Self {
        let text = value.get_ron();
        // Both are in the same text, so the distance is where the value starts.
        let start = text.as_ptr().addr() - self.file.text.as_ptr().addr();
        Self {
            text,
            start,
            ..self
        }
    }

    pub(crate) fn path(self) -> &'a str {
        &self.file.path
    }

    /// Reads it, or adds what is wrong with it to `problems`.
    pub(crate) fn read<T: Deserialize<'a>>(self, problems: &mut Vec<Problem>) -> Option<T> {
        match parse::read(self.text) {
            Ok(value) => Some(value),
            Err(mistake) => {
                let Mistake {
                    place,
                    field,
                    reason,
                } = *mistake;
                problems.push(Problem {
                    file: self.file.path.clone(),
                    place: Some(self.in_file(place)),
                    field,
                    reason,
                });
                None
            }
        }
    }

    /// A problem with all of it.
    pub(crate) fn problem(self, reason: Reason) -> Problem {
        Problem {
            file: self.file.path.clone(),
            place: Some(self.in_file(Place { line: 1, column: 1 })),
            field: None,
            reason,
        }
    }

    /// A problem with one of its fields.
    pub(crate) fn problem_in(self, field: &str, reason: Reason) -> Problem {
        Problem {
            field: Some(field.to_owned()),
            ..self.problem(reason)
        }
    }

    /// A problem with `part` of the text in one of its fields.
    pub(crate) fn problem_at(
        self,
        field: &str,
        (text, part): (&str, &str),
        reason: Reason,
    ) -> Problem {
        let inside = text.split_once(part).map_or(0, |(before, _)| before.len());
        let found = self.text.lines().zip(1..).find_map(|(written, line)| {
            let start = written.find(text)? + inside;
            let column = written.get(..start)?.chars().count() + 1;
            Some(Place { line, column })
        });
        Problem {
            // It may be there with an escape, such as `\u{61}`.
            place: found.map(|place| self.in_file(place)),
            ..self.problem_in(field, reason)
        }
    }

    /// One problem for each line that has this id. RON forgets where a value was,
    /// but an id can't be mistaken for anything else.
    pub(crate) fn mentions(self, field: Option<&str>, id: &str, reason: &Reason) -> Vec<Problem> {
        let problem = |place| Problem {
            place,
            field: field.map(str::to_owned),
            ..self.problem(reason.clone())
        };
        let quoted = format!("\"{id}\"");
        let found: Vec<Problem> = self
            .text
            .lines()
            .zip(1..)
            .filter(|(text, _)| !text.trim_start().starts_with("//"))
            .filter_map(|(text, line)| {
                let (before, _) = text.split_once(&quoted)?;
                let column = before.chars().count() + 1;
                Some(problem(Some(self.in_file(Place { line, column }))))
            })
            .collect();
        if found.is_empty() {
            // The id is there with an escape, such as `\u{61}`. It is still wrong.
            return vec![problem(None)];
        }
        found
    }

    /// Turns a place in this piece into a place in the file.
    fn in_file(self, Place { line, column }: Place) -> Place {
        let before = self.file.text.get(..self.start).unwrap_or_default();
        let last_line = before.rsplit('\n').next().unwrap_or_default();
        let is_first = line == 1;
        Place {
            line: line + before.matches('\n').count(),
            column: column
                + if is_first {
                    last_line.chars().count()
                } else {
                    0
                },
        }
    }
}
