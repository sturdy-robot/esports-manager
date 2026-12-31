// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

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

pub(crate) fn is_picture(id: &str) -> bool {
    PICTURES.contains(&id)
}
