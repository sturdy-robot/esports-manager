// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use domain::PictureId;
use serde::Deserialize;
use specta::Type;

use crate::Image;
use crate::photo::read_cut;

/// The face of the user's coach.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoachPicture {
    /// It comes with the game, so a save only needs its id.
    Drawn(PictureId),
    /// It comes from the user, so a save needs all of it.
    Own(Image),
}

/// The picture that the user chose in New Game.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ChosenPicture {
    /// The id of one that comes with the game.
    Drawn(String),
    /// The address from [`crate::cut_photo`].
    Own(String),
}

impl ChosenPicture {
    /// Returns nothing if the game never offered it.
    pub(crate) fn read(&self) -> Option<CoachPicture> {
        match self {
            Self::Drawn(id) if PICTURES.contains(&id.as_str()) => {
                id.parse().ok().map(CoachPicture::Drawn)
            }
            Self::Drawn(_) => None,
            Self::Own(address) => read_cut(address).map(CoachPicture::Own),
        }
    }
}

/// The pictures of a coach that come with the game. React has a drawing for each.
const PICTURES: [&str; 20 + 5] = [
    "picture:coach_1",
    "picture:coach_2",
    "picture:coach_3",
    "picture:coach_4",
    "picture:coach_5",
    "picture:coach_6",
    "picture:coach_7",
    "picture:coach_8",
    "picture:coach_9",
    "picture:coach_10",
    "picture:coach_11",
    "picture:coach_12",
    "picture:coach_13",
    "picture:coach_14",
    "picture:coach_15",
    "picture:coach_16",
    "picture:coach_17",
    "picture:coach_18",
    "picture:coach_19",
    "picture:coach_20",
    "picture:silhouette_1",
    "picture:silhouette_2",
    "picture:silhouette_3",
    "picture:silhouette_4",
    "picture:silhouette_5",
];

pub(crate) fn pictures() -> Vec<String> {
    PICTURES.map(str::to_owned).into()
}
