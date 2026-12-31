// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The pictures of people.

use app::{CoachPicture, Image, ImageFormat};
use diesel::prelude::{Insertable, Queryable, Selectable};
use diesel::sqlite::Sqlite;
use domain::PlayerId;

use crate::SaveError;
use crate::rows::{bad, id};
use crate::schema::{coach_picture, player_pictures};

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

fn read_format(text: &str, of: &str) -> Result<ImageFormat, SaveError> {
    ImageFormat::ALL
        .into_iter()
        .find(|format| format_text(*format) == text)
        .ok_or_else(|| bad(text, "picture format", of))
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
        let image = Image {
            format: read_format(&self.format, of)?,
            bytes: self.bytes,
        };
        Ok((id(of, "id", of)?, image))
    }
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = coach_picture, check_for_backend(Sqlite))]
pub(crate) struct CoachPictureRow {
    id: i32,
    drawn: Option<String>,
    format: Option<String>,
    bytes: Option<Vec<u8>>,
}

impl CoachPictureRow {
    pub(crate) fn new(picture: &CoachPicture) -> Self {
        let (drawn, format, bytes) = match picture {
            CoachPicture::Drawn(id) => (Some(id.to_string()), None, None),
            CoachPicture::Own(Image { format, bytes }) => {
                let format = format_text(*format).to_owned();
                (None, Some(format), Some(bytes.clone()))
            }
        };
        Self {
            id: 1,
            drawn,
            format,
            bytes,
        }
    }

    pub(crate) fn read(self) -> Result<CoachPicture, SaveError> {
        let of = "the coach";
        match (self.drawn, self.format, self.bytes) {
            (Some(drawn), None, None) => Ok(CoachPicture::Drawn(id(&drawn, "picture", of)?)),
            (None, Some(format), Some(bytes)) => Ok(CoachPicture::Own(Image {
                format: read_format(&format, of)?,
                bytes,
            })),
            _ => Err(bad("half a picture", "picture", of)),
        }
    }
}
