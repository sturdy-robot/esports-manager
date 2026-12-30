// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every message exists in every language and is used (ADR 0006).

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, anyhow};
use fluent_syntax::ast::{Entry, Resource};
use fluent_syntax::{parser, serializer};
use regex::Regex;

use crate::files::Source;

/// The language that every other one is compared with.
const REFERENCE: &str = "en";

/// Message ids of one language, each with the values it uses.
type Messages = BTreeMap<String, BTreeSet<String>>;

pub(crate) fn check(sources: &[Source]) -> Result<Vec<String>> {
    let languages = read(sources)?;
    let reference = languages
        .get(REFERENCE)
        .ok_or_else(|| anyhow!("locales/{REFERENCE} has no messages"))?;
    let mut problems = Vec::new();
    for (language, messages) in &languages {
        problems.extend(compare(reference, language, messages));
    }
    problems.extend(usage(reference, sources)?);
    Ok(problems)
}

fn read(sources: &[Source]) -> Result<BTreeMap<String, Messages>> {
    let value = Regex::new(r"\$([A-Za-z][\w-]*)")?;
    let mut languages: BTreeMap<String, Messages> = BTreeMap::new();
    for source in sources
        .iter()
        .filter(|source| source.has_extension(&["ftl"]))
    {
        let Some((language, _)) = source
            .path
            .strip_prefix("locales/")
            .and_then(|path| path.split_once('/'))
        else {
            continue;
        };
        let resource = parser::parse(source.text.as_str())
            .map_err(|(_, errors)| anyhow!("{}: {errors:?}", source.path))?;
        let messages = languages.entry(language.to_owned()).or_default();
        for entry in resource.body {
            if let Entry::Message(message) = &entry {
                let id = message.id.name.to_owned();
                let text = serializer::serialize(&Resource { body: vec![entry] });
                let values = value.captures_iter(&text).map(|found| found[1].to_owned());
                messages.insert(id, values.collect());
            }
        }
    }
    Ok(languages)
}

fn compare(reference: &Messages, language: &str, messages: &Messages) -> Vec<String> {
    let missing = reference
        .keys()
        .filter(|id| !messages.contains_key(*id))
        .map(|id| format!("locales/{language}: `{id}` is missing"));
    let extra = messages
        .keys()
        .filter(|id| !reference.contains_key(*id))
        .map(|id| format!("locales/{language}: `{id}` is not in {REFERENCE}"));
    let different = messages
        .iter()
        .filter(|(id, values)| {
            reference
                .get(*id)
                .is_some_and(|expected| expected != *values)
        })
        .map(|(id, _)| {
            format!("locales/{language}: `{id}` uses different values than {REFERENCE}")
        });
    missing.chain(extra).chain(different).collect()
}

/// Messages the code asks for and nobody wrote, and the reverse.
fn usage(reference: &Messages, sources: &[Source]) -> Result<Vec<String>> {
    let asked = Regex::new(
        r#"(?:<Localized\s[^>]*?\bid=|\bgetString\(\s*|\.text\(\s*|\bmessage=)"([^"]+)""#,
    )?;
    let mut used = BTreeSet::new();
    let mut problems = Vec::new();
    for source in sources.iter().filter(|source| is_product_code(source)) {
        let code = source.text.split("#[cfg(test)]").next().unwrap_or_default();
        for found in asked.captures_iter(code) {
            let id = &found[1];
            if !reference.contains_key(id) {
                problems.push(format!("{}: message `{id}` does not exist", source.path));
            }
            used.insert(id.to_owned());
        }
    }
    let unused = reference.keys().filter(|id| !used.contains(*id));
    problems.extend(unused.map(|id| format!("locales/{REFERENCE}: nothing uses `{id}`")));
    Ok(problems)
}

fn is_product_code(source: &Source) -> bool {
    let product = ["src/", "crates/", "src-tauri/"];
    source.has_extension(&["rs", "ts", "tsx"])
        && product.iter().any(|folder| source.path.starts_with(folder))
        && !source.path.contains("/tests/")
        && !source.path.contains(".test.")
}

#[cfg(test)]
mod tests {
    use super::check;
    use crate::files::source;

    fn problems(en: &str, pt: &str, code: &str) -> Vec<String> {
        check(&[
            source("locales/en/main.ftl", en),
            source("locales/pt-BR/main.ftl", pt),
            source("src/A.tsx", code),
        ])
        .unwrap()
    }

    const USED: &str = "<Localized\n  id=\"title\">";

    #[test]
    fn matching_languages_pass() {
        let translated = problems("title = Hi { $name }\n", "title = Oi { $name }\n", USED);
        assert_eq!(translated.len(), 0);
    }

    #[test]
    fn a_missing_translation_fails() {
        assert_eq!(problems("title = Hi\n", "# nothing\n", USED).len(), 1);
    }

    #[test]
    fn different_values_fail() {
        assert_eq!(
            problems("title = Hi { $name }\n", "title = Oi\n", USED).len(),
            1
        );
    }

    #[test]
    fn an_unused_message_fails() {
        assert_eq!(problems("title = Hi\n", "title = Oi\n", "").len(), 1);
    }

    #[test]
    fn an_unknown_message_fails() {
        let code = "<Localized id=\"title\" /> l10n.getString(\"nope\")";
        assert_eq!(problems("title = Hi\n", "title = Oi\n", code).len(), 1);
    }
}
