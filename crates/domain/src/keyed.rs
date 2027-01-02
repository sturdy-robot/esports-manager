// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;

use crate::id::is_name;

/// The name of something inside a bigger thing, such as a stage of a split.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key(String);

impl Key {
    /// Makes a key, or nothing if the text has more than lowercase letters,
    /// digits and `_`.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        is_name(text).then(|| Self(text.to_owned()))
    }
}

impl fmt::Display for Key {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// At least one thing, in an order that matters. Each has its own key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keyed<T, K = Key>(Vec<(K, T)>);

/// Why a list isn't a [`Keyed`].
#[derive(Debug, PartialEq, Eq)]
pub enum NotKeyed<K = Key> {
    /// It has nothing.
    Empty,
    /// Two things have this key.
    Repeated(K),
}

impl<T, K: Clone + PartialEq> Keyed<T, K> {
    /// Makes the list.
    ///
    /// # Errors
    ///
    /// Returns what is wrong if it is empty or repeats a key.
    pub fn new(things: Vec<(K, T)>) -> Result<Self, NotKeyed<K>> {
        if things.is_empty() {
            return Err(NotKeyed::Empty);
        }
        let repeated = things.iter().enumerate().find(|(index, (key, _))| {
            let before = things.iter().take(*index);
            before.into_iter().any(|(other, _)| other == key)
        });
        if let Some((_, (key, _))) = repeated {
            return Err(NotKeyed::Repeated(key.clone()));
        }
        Ok(Self(things))
    }

    /// The thing with this key.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<&T> {
        self.iter()
            .find(|(other, _)| *other == key)
            .map(|(_, thing)| thing)
    }

    /// The same keys, with other things.
    #[must_use]
    pub fn map<U>(self, change: impl Fn(T) -> U) -> Keyed<U, K> {
        let things = self.0.into_iter();
        Keyed(things.map(|(key, thing)| (key, change(thing))).collect())
    }

    /// Everything, in order.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &T)> {
        self.0.iter().map(|(key, thing)| (key, thing))
    }
}

#[cfg(test)]
mod tests {
    use super::{Key, Keyed, NotKeyed};

    fn key(text: &str) -> Key {
        Key::new(text).unwrap()
    }

    #[test]
    fn a_key_has_only_plain_characters() {
        assert_eq!(key("split_1").to_string(), "split_1");
        for wrong in ["", "Cup", "play-in", "a b"] {
            assert_eq!(Key::new(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn things_keep_their_order() {
        let things = Keyed::new(vec![(key("regular"), 1), (key("final"), 2)]).unwrap();
        let order: Vec<i32> = things.iter().map(|(_, thing)| *thing).collect();
        assert_eq!(order, [1, 2]);
        assert_eq!(things.get(&key("final")), Some(&2));
        assert_eq!(things.get(&key("cup")), None);
        let more = Keyed::new(vec![(key("regular"), 2), (key("final"), 3)]);
        assert_eq!(Ok(things.map(|thing| thing + 1)), more);
    }

    #[test]
    fn each_key_is_there_once() {
        assert_eq!(Keyed::<i32>::new(vec![]), Err(NotKeyed::Empty));
        let twice = vec![(key("a"), 1), (key("b"), 2), (key("a"), 3)];
        assert_eq!(Keyed::new(twice), Err(NotKeyed::Repeated(key("a"))));
    }
}
