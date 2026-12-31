// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;

/// What an [`Id`] names, such as a team. It keeps a team's id from being used
/// as a player's.
pub trait Kind {
    /// The part of the id before the colon.
    const NAME: &'static str;
}

/// The stable name of one thing in a package, such as `team:jacare`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Id<K> {
    name: String,
    kind: PhantomData<K>,
}

impl<K> Id<K> {
    /// Makes an id from the part after the colon. It returns nothing if the
    /// name has more than lowercase letters, digits and `_`, or if Windows
    /// can't have a file with it.
    #[must_use]
    pub fn new(name: &str) -> Option<Self> {
        let is_allowed = |byte: u8| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'_');
        let is_name = !name.is_empty() && name.bytes().all(is_allowed) && !is_device(name);
        is_name.then(|| Self {
            name: name.to_owned(),
            kind: PhantomData,
        })
    }
}

/// Windows keeps these names for devices, with any extension.
fn is_device(name: &str) -> bool {
    let is_port = |start| {
        name.strip_prefix(start)
            .is_some_and(|number| matches!(number.as_bytes(), [b'0'..=b'9']))
    };
    matches!(name, "con" | "prn" | "aux" | "nul") || is_port("com") || is_port("lpt")
}

impl<K: Kind> fmt::Display for Id<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}", K::NAME, self.name)
    }
}

/// The text isn't an id of the expected kind.
#[derive(Debug, PartialEq, Eq)]
pub struct NotAnId;

impl<K: Kind> FromStr for Id<K> {
    type Err = NotAnId;

    fn from_str(text: &str) -> Result<Self, NotAnId> {
        text.split_once(':')
            .filter(|(kind, _)| *kind == K::NAME)
            .and_then(|(_, name)| Self::new(name))
            .ok_or(NotAnId)
    }
}

#[cfg(test)]
mod tests {
    use super::{Id, NotAnId};
    use crate::{PlayerId, TeamId};

    #[test]
    fn an_id_reads_back_what_it_writes() {
        let id: TeamId = "team:jacare_2".parse().unwrap();
        assert_eq!(id.to_string(), "team:jacare_2");
        assert_eq!(Some(id), Id::new("jacare_2"));
    }

    #[test]
    fn an_id_of_another_kind_is_refused() {
        assert_eq!("team:pavio".parse::<PlayerId>(), Err(NotAnId));
        assert_eq!("pavio".parse::<PlayerId>(), Err(NotAnId));
    }

    #[test]
    fn a_name_works_on_every_system() {
        for name in ["", "Pavio", "cipó", "a b", "a-b", "../a", "a:b"] {
            assert_eq!(TeamId::new(name), None, "{name}");
        }
        for device in ["con", "prn", "aux", "nul", "com1", "lpt9"] {
            assert_eq!(TeamId::new(device), None, "{device}");
        }
        for name in ["conga", "com", "com10", "comx", "lpt"] {
            assert!(TeamId::new(name).is_some(), "{name}");
        }
    }
}
