// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks a value while RON still knows its line, with the rule that `domain`
//! or a genre gives.
//!
//! Serde carries an error only as text, so the rule crosses it as a word and
//! [`reason`] reads that word back.

use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;
use std::sync::LazyLock;

use app::{NewsFact, PackageId, Reason, Rule, Version};
use domain::{
    About, BackgroundId, BadFact, BestOf, Colour, Count, Country, Date, ExcerptId, Headline, Key,
    Language, Locale, Name, Paragraph, PlayerId, PortalId, QuoteId, RegionId, SceneId, Skill,
    StartDates, StoryId, StorylineId, Tag, TeamId, TournamentId, Trait,
};
use moba::RoleId;
use serde::de::{
    Deserialize, Deserializer, EnumAccess, Error, MapAccess, Unexpected, VariantAccess, Visitor,
};

use crate::raw;

const REPEATED: &str = "repeated";

const NAME: Rule = Rule::Name { most: Name::MOST };

const ABOUT: Rule = Rule::About { most: About::MOST };

const HEADLINE: Rule = Rule::Headline {
    most: Headline::MOST,
};

const PARAGRAPH: Rule = Rule::Paragraph {
    most: Paragraph::MOST,
};

const SKILL: Rule = Rule::Skill {
    least: Skill::LEAST,
    most: Skill::MOST,
};

const COUNT: Rule = Rule::Count {
    least: Count::LEAST,
    most: Count::MOST,
};

const BEST_OF: Rule = Rule::BestOf { most: BestOf::MOST };

const RULES: [Rule; 30] = [
    NAME,
    ABOUT,
    HEADLINE,
    PARAGRAPH,
    Rule::Locale,
    Rule::Colour,
    Rule::PortalId,
    Rule::SceneId,
    Rule::StoryId,
    Rule::StorylineId,
    Rule::ExcerptId,
    Rule::QuoteId,
    Rule::Amount,
    Rule::Tag,
    SKILL,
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
    Rule::TournamentId,
    Rule::Key,
    COUNT,
    BEST_OF,
    Rule::Version,
];

fn word(rule: Rule) -> String {
    format!("{rule:?}")
}

/// Reads back why a value was refused.
pub(crate) fn reason(expected: &str, found: String) -> Reason {
    if expected == REPEATED {
        return Reason::Repeated(found);
    }
    RULES
        .into_iter()
        .find(|rule| word(*rule) == expected)
        .map_or(Reason::Grammar(app::Grammar::Other), |rule| {
            Reason::NotAllowed { rule, found }
        })
}

/// A type with a rule, and how a package writes it.
pub(crate) trait Check: Sized {
    type Written: for<'de> Deserialize<'de> + ToString;
    const RULE: Rule;
    fn check(written: &Self::Written) -> Option<Self>;
}

/// A value that follows its rule.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Checked<T>(pub(crate) T);

impl<'de, T: Check> Deserialize<'de> for Checked<T> {
    fn deserialize<D: Deserializer<'de>>(reader: D) -> Result<Self, D::Error> {
        let written = T::Written::deserialize(reader)?;
        T::check(&written)
            .map(Self)
            .ok_or_else(|| refuse(&written.to_string(), &word(T::RULE)))
    }
}

fn refuse<E: Error>(found: &str, rule: &str) -> E {
    E::invalid_value(Unexpected::Other(found), &rule)
}

impl Check for Skill {
    type Written = i64;
    const RULE: Rule = SKILL;
    fn check(written: &i64) -> Option<Self> {
        Self::new(*written)
    }
}

impl Check for Trait {
    type Written = i64;
    const RULE: Rule = SKILL;
    fn check(written: &i64) -> Option<Self> {
        Self::new(*written)
    }
}

impl Check for Count {
    type Written = i64;
    const RULE: Rule = COUNT;
    fn check(written: &i64) -> Option<Self> {
        Self::new(*written)
    }
}

impl Check for BestOf {
    type Written = i64;
    const RULE: Rule = BEST_OF;
    fn check(written: &i64) -> Option<Self> {
        Self::new(*written)
    }
}

impl Check for StartDates {
    type Written = raw::Start;
    const RULE: Rule = Rule::StartDates;
    fn check(written: &raw::Start) -> Option<Self> {
        let raw::Start {
            season: Checked(season),
            roster: Checked(roster),
        } = written;
        Self::new(*season, *roster)
    }
}

/// Every other rule is about a text.
macro_rules! check_text {
    ($($type:ty, $rule:expr, $check:expr;)+) => {$(
        impl Check for $type {
            type Written = String;
            const RULE: Rule = $rule;
            fn check(written: &String) -> Option<Self> {
                $check(written)
            }
        }
    )+};
}

check_text! {
    Name, NAME, Name::new;
    About, ABOUT, About::new;
    Headline, HEADLINE, Headline::new;
    Paragraph, PARAGRAPH, Paragraph::new;
    Locale, Rule::Locale, Locale::new;
    Colour, Rule::Colour, Colour::new;
    PortalId, Rule::PortalId, |text: &str| text.parse().ok();
    SceneId, Rule::SceneId, |text: &str| text.parse().ok();
    StoryId, Rule::StoryId, |text: &str| text.parse().ok();
    StorylineId, Rule::StorylineId, |text: &str| text.parse().ok();
    ExcerptId, Rule::ExcerptId, |text: &str| text.parse().ok();
    QuoteId, Rule::QuoteId, |text: &str| text.parse().ok();
    Tag, Rule::Tag, Tag::new;
    Country, Rule::Country, Country::new;
    Language, Rule::Language, Language::new;
    Date, Rule::Date, date;
    RegionId, Rule::RegionId, |text: &str| text.parse().ok();
    BackgroundId, Rule::BackgroundId, |text: &str| text.parse().ok();
    TeamId, Rule::TeamId, |text: &str| text.parse().ok();
    RoleId, Rule::RoleId, |text: &str| text.parse().ok();
    PackageId, Rule::PackageId, |text: &str| text.parse().ok();
    PlayerId, Rule::PlayerId, |text: &str| text.parse().ok();
    TournamentId, Rule::TournamentId, |text: &str| text.parse().ok();
    Key, Rule::Key, Key::new;
    Version, Rule::Version, |text: &str| text.parse().ok();
}

/// jiff also reads dates with a time, and other ways to write one. Packages have
/// only one.
fn date(text: &str) -> Option<Date> {
    let date: Date = text.parse().ok()?;
    (date.to_string() == text).then_some(date)
}

/// A map that refuses a key it already has. RON keeps the last one and says nothing.
#[derive(Debug)]
pub(crate) struct UniqueMap<K, V>(pub(crate) BTreeMap<K, V>);

impl<'de, K, V> Deserialize<'de> for UniqueMap<Checked<K>, V>
where
    K: Check + Ord,
    V: Deserialize<'de>,
{
    fn deserialize<D: Deserializer<'de>>(reader: D) -> Result<Self, D::Error> {
        reader.deserialize_map(UniqueVisitor(PhantomData))
    }
}

struct UniqueVisitor<K, V>(PhantomData<(K, V)>);

impl<'de, K, V> Visitor<'de> for UniqueVisitor<K, V>
where
    K: Check + Ord,
    V: Deserialize<'de>,
{
    type Value = UniqueMap<Checked<K>, V>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a map")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut pairs: A) -> Result<Self::Value, A::Error> {
        let mut map = BTreeMap::new();
        while let Some(written) = pairs.next_key::<K::Written>()? {
            let text = written.to_string();
            let key = K::check(&written).ok_or_else(|| refuse(&text, &word(K::RULE)))?;
            if map.insert(Checked(key), pairs.next_value()?).is_some() {
                return Err(refuse(&text, REPEATED));
            }
        }
        Ok(UniqueMap(map))
    }
}

/// The names that a fact can have in a file.
static FACTS: LazyLock<Vec<&'static str>> = LazyLock::new(|| NewsFact::names().collect());

/// Something that can be true about a match, such as `Upset` or `WinnerWon(3)`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct WrittenFact(pub(crate) NewsFact);

impl<'de> Deserialize<'de> for WrittenFact {
    fn deserialize<D: Deserializer<'de>>(reader: D) -> Result<Self, D::Error> {
        reader.deserialize_enum("Fact", &FACTS, FactVisitor)
    }
}

/// A name without quotes. RON only reads one for someone who asks for it.
struct FactName(String);

impl<'de> Deserialize<'de> for FactName {
    fn deserialize<D: Deserializer<'de>>(reader: D) -> Result<Self, D::Error> {
        reader.deserialize_identifier(FactNameVisitor)
    }
}

struct FactNameVisitor;

impl Visitor<'_> for FactNameVisitor {
    type Value = FactName;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the name of a fact")
    }

    fn visit_str<E: Error>(self, name: &str) -> Result<FactName, E> {
        Ok(FactName(name.to_owned()))
    }
}

struct FactVisitor;

impl<'de> Visitor<'de> for FactVisitor {
    type Value = WrittenFact;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a fact")
    }

    fn visit_enum<A: EnumAccess<'de>>(self, fact: A) -> Result<WrittenFact, A::Error> {
        let (FactName(name), rest) = fact.variant()?;
        let number = match NewsFact::named(&name, None) {
            Ok(fact) => {
                rest.unit_variant()?;
                return Ok(WrittenFact(fact));
            }
            Err(BadFact::Unknown) => return Err(A::Error::unknown_variant(&name, &FACTS)),
            Err(BadFact::NoNumber | BadFact::Count | BadFact::Amount) => {
                rest.newtype_variant::<i64>()?
            }
        };
        let fact = NewsFact::named(&name, Some(number));
        fact.map(WrittenFact).map_err(|wrong| {
            let rule = match wrong {
                BadFact::Count => COUNT,
                BadFact::Unknown | BadFact::NoNumber | BadFact::Amount => Rule::Amount,
            };
            refuse(&number.to_string(), &word(rule))
        })
    }
}

/// A map whose order matters. Whoever uses it checks for repeated keys.
#[derive(Debug)]
pub(crate) struct Pairs<K, V>(pub(crate) Vec<(K, V)>);

impl<K, V> Default for Pairs<K, V> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<'de, K: Deserialize<'de>, V: Deserialize<'de>> Deserialize<'de> for Pairs<K, V> {
    fn deserialize<D: Deserializer<'de>>(reader: D) -> Result<Self, D::Error> {
        reader.deserialize_map(PairsVisitor(PhantomData))
    }
}

struct PairsVisitor<K, V>(PhantomData<(K, V)>);

impl<'de, K: Deserialize<'de>, V: Deserialize<'de>> Visitor<'de> for PairsVisitor<K, V> {
    type Value = Pairs<K, V>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a map")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut pairs = Vec::new();
        while let Some(pair) = map.next_entry()? {
            pairs.push(pair);
        }
        Ok(Pairs(pairs))
    }
}

#[cfg(test)]
mod tests {
    use domain::{Language, Skill};
    use serde::Deserialize;
    use serde::de::value::{Error, U8Deserializer};

    use super::{Checked, FactName, UniqueMap, WrittenFact};

    #[test]
    fn a_map_says_what_it_is_to_any_format() {
        let number = U8Deserializer::<Error>::new(1);
        let read = UniqueMap::<Checked<Language>, Checked<Skill>>::deserialize(number);
        assert!(read.unwrap_err().to_string().contains("a map"));
    }

    #[test]
    fn a_fact_says_what_it_is_to_any_format() {
        let number = || U8Deserializer::<Error>::new(1);
        let fact = WrittenFact::deserialize(number()).unwrap_err();
        assert!(fact.to_string().ends_with("expected a fact"));
        let name = FactName::deserialize(number()).map(|FactName(name)| name);
        let wrong = name.unwrap_err().to_string();
        assert!(wrong.ends_with("expected the name of a fact"));
    }
}
