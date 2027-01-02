// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::article_pictures;
use super::save;
use crate::{Image, ImageFormat, Pictures};

// spec: NEWS-027
#[test]
fn an_article_has_the_pictures_of_both_teams() {
    let mut save = save(2);
    let image = || Image {
        format: ImageFormat::Png,
        bytes: vec![1],
    };
    save.pictures = [("player:bia".parse().unwrap(), image())].into();
    save.rival_pictures = [("player:rival".parse().unwrap(), image())].into();
    let mut shown = |number| {
        let pictures = article_pictures(&mut save, number).unwrap();
        pictures.into_keys().collect::<Vec<_>>()
    };
    assert_eq!(shown(1), ["player:bia", "player:rival"]);
    let none: Vec<String> = Pictures::new().into_keys().collect();
    assert_eq!(shown(2), none, "satire names nobody");
    assert_eq!(shown(3), none, "there is no third article");
}
