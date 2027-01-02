// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Turns what people say into what the game uses.

use app::{BadNews, NewsFact, Problem, Reason, Rule};
use domain::{Description, Gap, Quote, QuoteRule, Voice};

use super::{Words, excerpt, in_each_language};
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
    } = piece.read(problems)?;
    let when = excerpt::facts(when);
    let when = when.map_err(|reason| problems.push(piece.problem_in("when", reason)));
    let rule = QuoteRule {
        voice: match by {
            raw::Voice::Winner => Voice::Winner,
            raw::Voice::Loser => Voice::Loser,
            raw::Voice::Teammate => Voice::Teammate,
            raw::Voice::Player => Voice::Player,
        },
        nature: written_nature.map(nature),
        when: when.ok()?,
        unless: unless.into_iter().flatten().map(|fact| fact.0).collect(),
    };
    if !rule.knows_who() {
        problems.push(piece.problem_in("by", Reason::News(BadNews::UnknownSpeaker)));
        return None;
    }
    let mut allowed = NewsFact::gaps_of(&rule.when);
    allowed.push(Gap::SPEAKER);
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
    })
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
