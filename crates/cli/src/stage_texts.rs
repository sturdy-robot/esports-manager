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
        BadStage::NoSuchPlaces { stage, most } => texts.text(
            "problem-no-such-places",
            &[
                ("stage", stage.to_string().into()),
                ("most", (*most).into()),
            ],
        ),
        BadStage::PlaceTwice { stage, place } => texts.text(
            "problem-place-twice",
            &[
                ("stage", stage.to_string().into()),
                ("place", (*place).into()),
            ],
        ),
        BadStage::StartsOnFreeDay => texts.text("problem-starts-on-free-day", &[]),
        BadStage::TooEarly { stage, ends } => texts.text(
            "problem-too-early",
            &[
                ("stage", stage.to_string().into()),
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
