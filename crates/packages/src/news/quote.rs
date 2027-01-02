// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Turns what people say into what the game uses.

use app::{BadNews, NewsFact, Problem, Reason, Rule};
use domain::{Description, Keyed, Locale, Quote, QuoteRule, ShortQuote, Voice};

use super::{Words, excerpt, in_each_language};
use crate::checked::{Checked, Pairs};
use crate::piece::Piece;
use crate::raw::news as raw;

/// Reads a quote, or adds what is wrong with it to `problems`.
pub(super) fn quote(piece: Piece<'_>, problems: &mut Vec<Problem>) -> Option<Quote<NewsFact>> {
    let raw::Quote {
        by,
        nature: written_nature,
        when,
        unless,
        text,
        short,
    } = piece.read(problems)?;
    let when = excerpt::facts(when);
    let when = when.map_err(|reason| problems.push(piece.problem_in("when", reason)));
    let rule = QuoteRule {
        voice: match by {
            raw::Voice::Winner => Voice::Winner,
            raw::Voice::Loser => Voice::Loser,
            raw::Voice::Teammate => Voice::Teammate,
            raw::Voice::Player => Voice::Player,
            raw::Voice::Talker => Voice::Talker,
            raw::Voice::Target => Voice::Target,
        },
        nature: written_nature.map(nature),
        when: when.ok()?,
        unless: unless.into_iter().flatten().map(|fact| fact.0).collect(),
    };
    let wrong = excerpt::other_moment(&rule.when, &rule.unless, rule.voice.is_before_match());
    if let Some((field, reason)) = wrong {
        problems.push(piece.problem_in(field, reason));
        return None;
    }
    if !rule.knows_who() {
        problems.push(piece.problem_in("by", Reason::News(BadNews::UnknownSpeaker)));
        return None;
    }
    if !has_right_words(rule.voice, &text, short.as_ref()) {
        problems.push(piece.problem_in("short", Reason::News(BadNews::NotInQuote)));
        return None;
    }
    let short = match short {
        Some(short) => Some(short_words(piece, short, problems)?),
        None => None,
    };
    let allowed = NewsFact::gaps_said(rule.voice, &rule.when);
    let texts = in_each_language(
        piece,
        text,
        problems,
        |locale, written: String, problems| {
            let words = Words {
                piece,
                locale,
                allowed: &allowed,
            };
            let most = QuoteRule::<NewsFact>::MOST;
            words.short(&written, (Rule::Paragraph { most }, most), problems)
        },
    );
    Some(Quote {
        rule,
        texts: texts?,
        short,
    })
}

/// Whether these words are in a text, where the game never fills in or chooses others.
fn is_outside_braces(short: &str, text: &str) -> bool {
    let parts = text.split('{');
    let mut plain = parts.map(|part| part.rsplit_once('}').map_or(part, |(_, after)| after));
    plain.any(|plain| plain.contains(short))
}

/// Whether a talker's quote, and no other, has a few words for a title in each of its
/// languages, which are in the quote exactly like that.
fn has_right_words(
    voice: Voice,
    Pairs(text): &Pairs<Checked<Locale>, String>,
    short: Option<&Pairs<Checked<Locale>, String>>,
) -> bool {
    let Some(Pairs(short)) = short else {
        return voice != Voice::Talker;
    };
    let has_words = |(Checked(language), words): &(Checked<Locale>, String)| {
        let mut short = short.iter();
        short.any(|(Checked(own), short)| own == language && is_outside_braces(short, words))
    };
    voice == Voice::Talker && short.len() == text.len() && text.iter().all(has_words)
}

fn short_words(
    piece: Piece<'_>,
    written: Pairs<Checked<Locale>, String>,
    problems: &mut Vec<Problem>,
) -> Option<Keyed<ShortQuote, Locale>> {
    let most = ShortQuote::MOST;
    let read = |locale: &Locale, words: String, problems: &mut Vec<Problem>| {
        let read = ShortQuote::new(&words);
        if read.is_none() {
            let (rule, found) = (Rule::Headline { most }, words);
            let reason = Reason::NotAllowed { rule, found };
            problems.push(piece.problem_in(&format!("short.{locale}"), reason));
        }
        read
    };
    in_each_language(piece, written, problems, read)
}

const fn nature(nature: raw::Nature) -> Description {
    match nature {
        raw::Nature::Ambitious => Description::Ambitious,
        raw::Nature::EasyGoing => Description::EasyGoing,
        raw::Nature::Loyal => Description::Loyal,
        raw::Nature::Restless => Description::Restless,
        raw::Nature::HotHeaded => Description::HotHeaded,
        raw::Nature::Calm => Description::Calm,
        raw::Nature::HardWorking => Description::HardWorking,
        raw::Nature::LaidBack => Description::LaidBack,
        raw::Nature::Proud => Description::Proud,
        raw::Nature::Modest => Description::Modest,
        raw::Nature::TeamPlayer => Description::TeamPlayer,
        raw::Nature::Reserved => Description::Reserved,
    }
}
