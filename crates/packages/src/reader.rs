// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reads the things of a file, one after the other.

use std::collections::BTreeMap;

use app::{Problem, Reason};
use domain::{Id, Kind};
use serde::Deserialize;

use crate::checked::{Check, Checked, Pairs};
use crate::piece::Piece;
use crate::raw;

/// A thing, and the text that a problem with it must point at.
pub(crate) struct Entry<'a, T> {
    pub(crate) value: T,
    pub(crate) piece: Piece<'a>,
}

pub(crate) type Entries<'a, K, T> = BTreeMap<Id<K>, Entry<'a, T>>;

/// Where an id was seen last.
pub(crate) struct Seen<'a> {
    /// The package's place in the world.
    package: usize,
    file: &'a str,
}

/// Reads the things of one file into their lists, and writes down what goes wrong.
pub(crate) struct Reader<'a, 'draft> {
    pub(crate) whole: Piece<'a>,
    pub(crate) package: usize,
    pub(crate) problems: &'draft mut Vec<Problem>,
    pub(crate) ids: &'draft mut BTreeMap<String, Seen<'a>>,
}

impl<'a> Reader<'a, '_> {
    pub(crate) fn add<K, Raw, T>(
        &mut self,
        things: raw::Things<'a>,
        entries: &mut Entries<'a, K, T>,
        convert: impl Fn(Raw) -> Result<T, Reason>,
    ) where
        K: Kind + Ord,
        Id<K>: Check,
        Raw: Deserialize<'a>,
    {
        self.add_parts(things, entries, |piece, problems| {
            convert(piece.read(problems)?)
                .map_err(|reason| problems.push(piece.problem(reason)))
                .ok()
        });
    }

    /// For things that are too big to read in one go.
    pub(crate) fn add_parts<K, T>(
        &mut self,
        things: raw::Things<'a>,
        entries: &mut Entries<'a, K, T>,
        read: impl Fn(Piece<'a>, &mut Vec<Problem>) -> Option<T>,
    ) where
        K: Kind + Ord,
        Id<K>: Check,
    {
        self.add_named(things, entries, |_, piece, problems| read(piece, problems));
    }

    /// The same for things that have to know their id. It is not there if it is
    /// wrong, and then nobody will use the thing.
    pub(crate) fn add_named<K, T>(
        &mut self,
        Pairs(things): raw::Things<'a>,
        entries: &mut Entries<'a, K, T>,
        read: impl Fn(Option<&Id<K>>, Piece<'a>, &mut Vec<Problem>) -> Option<T>,
    ) where
        K: Kind + Ord,
        Id<K>: Check,
    {
        for (id, thing) in things {
            let id = self.add_id(self.whole.part(id));
            let piece = self.whole.part(thing);
            let value = read(id.as_ref(), piece, self.problems);
            // Whatever isn't there already has its own problem.
            entries.extend(
                id.zip(value)
                    .map(|(id, value)| (id, Entry { value, piece })),
            );
        }
    }

    fn add_id<K: Kind>(&mut self, piece: Piece<'a>) -> Option<Id<K>>
    where
        Id<K>: Check,
    {
        let Checked(id): Checked<Id<K>> = piece.read(self.problems)?;
        let text = id.to_string();
        let seen = Seen {
            package: self.package,
            file: piece.path(),
        };
        if let Some(first) = self.ids.insert(text.clone(), seen)
            && first.package == self.package
        {
            let reason = Reason::SameId {
                id: text.clone(),
                first: first.file.to_owned(),
            };
            self.problems.extend(piece.mentions(None, &text, &reason));
        }
        Some(id)
    }
}

pub(crate) fn values<K: Ord, T>(entries: Entries<'_, K, T>) -> BTreeMap<Id<K>, T> {
    entries
        .into_iter()
        .map(|(id, entry)| (id, entry.value))
        .collect()
}
