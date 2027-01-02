// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Says why a stage of a tournament can't be played.

use app::BadStage;

use crate::texts::{TextError, Texts};

pub(crate) fn bad_stage(texts: &Texts, reason: &BadStage) -> Result<String, TextError> {
    match reason {
        BadStage::TeamCount { found, most } => texts.text(
            "problem-team-count",
            &[("found", (*found).into()), ("most", (*most).into())],
        ),
        BadStage::NoSuchStage(stage) => texts.text(
            "problem-no-such-stage",
            &[("stage", stage.to_string().into())],
        ),
        BadStage::Room { room, found } => texts.text(
            "problem-room",
            &[("room", (*room).into()), ("found", (*found).into())],
        ),
        BadStage::NoSuchSplit(part) => texts.text(
            "problem-no-such-split",
            &[("part", part.to_string().into())],
        ),
        BadStage::NoSuchPlaces { of, most } => texts.text(
            "problem-no-such-places",
            &[("stage", of.to_string().into()), ("most", (*most).into())],
        ),
        BadStage::Backwards(part) => texts.text(
            "problem-places-backwards",
            &[("part", part.to_string().into())],
        ),
        BadStage::PlaceTwice { of, place } => texts.text(
            "problem-place-twice",
            &[("stage", of.to_string().into()), ("place", (*place).into())],
        ),
        BadStage::SameTeam(both) => {
            let [first, second] = both.each_ref().map(ToString::to_string);
            let names = [("first", first.into()), ("second", second.into())];
            texts.text("problem-same-team", &names)
        }
        BadStage::StartsOnFreeDay => texts.text("problem-starts-on-free-day", &[]),
        BadStage::Circle(part) => {
            texts.text("problem-circle", &[("part", part.to_string().into())])
        }
        BadStage::TooEarly { of, ends } => texts.text(
            "problem-too-early",
            &[
                ("stage", of.to_string().into()),
                ("ends", ends.to_string().into()),
            ],
        ),
        BadStage::NoSuchSide(side) => {
            texts.text("problem-no-such-side", &[("side", side.to_string().into())])
        }
        BadStage::SideTwice(side) => {
            texts.text("problem-side-twice", &[("side", side.to_string().into())])
        }
        BadStage::SideUnused(side) => {
            texts.text("problem-side-unused", &[("side", side.to_string().into())])
        }
        BadStage::MatchTooEarly(game) => texts.text(
            "problem-match-too-early",
            &[("match", game.to_string().into())],
        ),
    }
}

/// The first and the last day that a match can have.
pub(crate) fn outside_season(
    texts: &Texts,
    (first, last): (&impl ToString, &impl ToString),
) -> Result<String, TextError> {
    let days = [
        ("first", first.to_string().into()),
        ("last", last.to_string().into()),
    ];
    texts.text("problem-outside-season", &days)
}
