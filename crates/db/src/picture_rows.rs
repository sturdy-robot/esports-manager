// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The pictures of players.

use app::{Image, ImageFormat};
use diesel::prelude::{Insertable, Queryable, Selectable};
use diesel::sqlite::Sqlite;
use domain::PlayerId;

use crate::SaveError;
use crate::rows::{bad, id};
use crate::schema::player_pictures;

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = player_pictures, check_for_backend(Sqlite))]
pub(crate) struct PictureRow {
    player: String,
    format: String,
    bytes: Vec<u8>,
}

const fn format_text(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Svg => "svg",
        ImageFormat::Png => "png",
        ImageFormat::Jpeg => "jpeg",
        ImageFormat::WebP => "webp",
    }
}

impl PictureRow {
    pub(crate) fn new(player: &PlayerId, image: &Image) -> Self {
        let Image { format, bytes } = image;
        Self {
            player: player.to_string(),
            format: format_text(*format).to_owned(),
            bytes: bytes.clone(),
        }
    }

    pub(crate) fn read(self) -> Result<(PlayerId, Image), SaveError> {
        let of = &self.player;
        let format = ImageFormat::ALL
            .into_iter()
            .find(|format| format_text(*format) == self.format)
            .ok_or_else(|| bad(&self.format, "picture format", of))?;
        let image = Image {
            format,
            bytes: self.bytes,
        };
        Ok((id(of, "id", of)?, image))
    }
}
