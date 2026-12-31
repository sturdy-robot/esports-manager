// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/// The pictures of a coach that come with the game. React has a drawing for each.
const PICTURES: [&str; 5] = [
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
