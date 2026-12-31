// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The user's own picture of their coach, from the file they chose to the small
//! square that a save keeps.

use std::io::Cursor;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::{FilterType, overlay};
use image::{DynamicImage, ImageDecoder, ImageReader, ImageResult, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::{Image, ImageFormat};

/// The largest file.
pub(crate) const MOST_MEGABYTES: u32 = 20;
const MEGABYTE: usize = 1024 * 1024;

/// The most pixels. A small file can have far more, and they all go in memory.
const MOST_MEGAPIXELS: u32 = 50;

/// The shortest side that isn't blurry even in a list, in pixels.
const LEAST_SIDE: u32 = 128;

/// Shorter sides than this can look blurry where the picture is large.
const SHARP_SIDE: u32 = 256;

/// The longest side of the picture in the save.
const MOST_SIDE: u32 = 512;

/// The longest side of the picture that the user cuts on the screen.
const PREVIEW_SIDE: u32 = 960;

/// Out of 100. No difference shows on a face.
const QUALITY: u8 = 90;

/// What shows through a transparent picture: the wall behind the drawn coaches.
const WALL: Rgba<u8> = Rgba([43, 47, 55, 255]);

/// The formats of pixels that every browser shows.
const READABLE: [(image::ImageFormat, ImageFormat); 3] = [
    (image::ImageFormat::Png, ImageFormat::Png),
    (image::ImageFormat::Jpeg, ImageFormat::Jpeg),
    (image::ImageFormat::WebP, ImageFormat::WebP),
];

/// What a picture made of pixels says about itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Measured {
    /// How to read it.
    pub format: ImageFormat,
    /// Its sides, in pixels.
    pub width: u32,
    /// See `width`.
    pub height: u32,
}

/// Reads only the start of the file, because a small one can have huge sides.
/// The name of a file may be wrong, so this doesn't need it. Returns nothing if
/// this isn't a PNG, JPEG or WebP picture.
#[must_use]
pub fn measure(bytes: &[u8]) -> Option<Measured> {
    let found = image::guess_format(bytes).ok()?;
    let (_, format) = READABLE.into_iter().find(|(one, _)| *one == found)?;
    let reader = ImageReader::with_format(Cursor::new(bytes), found);
    let (width, height) = reader.into_dimensions().ok()?;
    Some(Measured {
        format,
        width,
        height,
    })
}

/// A picture that the user chose, before they cut it.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct Photo {
    /// The address of a copy that fits on the screen.
    pub preview: String,
    /// The sides of the real picture, in pixels.
    pub width: u32,
    /// See `width`.
    pub height: u32,
    /// The shortest side of a part, in pixels.
    pub least: u32,
    /// Whether all of it can still look blurry.
    pub is_small: bool,
}

/// The square part of a photo that the user keeps, in its real pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
pub struct Part {
    /// How far it is from the left.
    pub left: u32,
    /// How far it is from the top.
    pub top: u32,
    /// Its width and its height.
    pub side: u32,
}

/// Why a picture can't be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum BadPhoto {
    /// It isn't a PNG, JPEG or WebP file.
    Unknown,
    /// It is one, but its pixels can't be read.
    Damaged,
    /// The file is too big.
    Heavy {
        /// The most megabytes.
        most: u32,
    },
    /// It has too many pixels.
    Large {
        /// The most megapixels.
        most: u32,
    },
    /// A side is too short.
    Small {
        /// The fewest pixels.
        least: u32,
    },
    /// The part isn't inside the picture, or is too small. The page never asks
    /// for one.
    NoSuchPart,
}

/// Opens a file that the user chose. The file comes in base64.
///
/// # Errors
///
/// Returns the reason if it can't be used.
pub fn open_photo(file: &str) -> Result<Photo, BadPhoto> {
    let photo = read(file)?;
    let (width, height) = (photo.width(), photo.height());
    let side = PREVIEW_SIDE.min(width.max(height));
    let small = photo.thumbnail(side, side);
    Ok(Photo {
        preview: jpeg(&small)?.address(),
        width,
        height,
        least: LEAST_SIDE,
        is_small: width.min(height) < SHARP_SIDE,
    })
}

/// Cuts a part out of the same file, and returns the address of a new picture.
/// It has nothing else that was in the file, such as where a photo was taken.
///
/// # Errors
///
/// Returns the reason if it can't be cut.
pub fn cut_photo(file: &str, part: Part) -> Result<String, BadPhoto> {
    let photo = read(file)?;
    let Part { left, top, side } = part;
    let fits = |start: u32, whole: u32| start.checked_add(side).is_some_and(|end| end <= whole);
    if side < LEAST_SIDE || !fits(left, photo.width()) || !fits(top, photo.height()) {
        return Err(BadPhoto::NoSuchPart);
    }
    let small = side.min(MOST_SIDE);
    let cut =
        photo
            .crop_imm(left, top, side, side)
            .resize_exact(small, small, FilterType::Lanczos3);
    Ok(jpeg(&cut)?.address())
}

/// Reads an address from [`cut_photo`] back. Returns nothing for any other.
pub(crate) fn read_cut(address: &str) -> Option<Image> {
    let image = Image::from_address(address, ImageFormat::Jpeg)?;
    let Measured {
        format,
        width,
        height,
    } = measure(&image.bytes)?;
    let is_cut =
        format == image.format && width == height && (LEAST_SIDE..=MOST_SIDE).contains(&width);
    is_cut.then_some(image)
}

fn read(file: &str) -> Result<DynamicImage, BadPhoto> {
    let bytes = STANDARD.decode(file).map_err(|_| BadPhoto::Unknown)?;
    if bytes.len() > MOST_MEGABYTES as usize * MEGABYTE {
        return Err(BadPhoto::Heavy {
            most: MOST_MEGABYTES,
        });
    }
    let Measured { width, height, .. } = measure(&bytes).ok_or(BadPhoto::Unknown)?;
    if u64::from(width) * u64::from(height) > u64::from(MOST_MEGAPIXELS) * 1_000_000 {
        return Err(BadPhoto::Large {
            most: MOST_MEGAPIXELS,
        });
    }
    if width.min(height) < LEAST_SIDE {
        return Err(BadPhoto::Small { least: LEAST_SIDE });
    }
    upright(&bytes).map_err(|_| BadPhoto::Damaged)
}

/// A phone stores a photo as its sensor saw it, and says how to turn it.
fn upright(bytes: &[u8]) -> ImageResult<DynamicImage> {
    let mut decoder = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()?
        .into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut photo = DynamicImage::from_decoder(decoder)?;
    photo.apply_orientation(orientation);
    Ok(photo)
}

fn jpeg(picture: &DynamicImage) -> Result<Image, BadPhoto> {
    let mut whole = RgbaImage::from_pixel(picture.width(), picture.height(), WALL);
    overlay(&mut whole, &picture.to_rgba8(), 0, 0);
    let whole = DynamicImage::from(whole).into_rgb8();
    let mut bytes = Vec::new();
    whole
        .write_with_encoder(JpegEncoder::new_with_quality(&mut bytes, QUALITY))
        .map_err(|_| BadPhoto::Damaged)?;
    Ok(Image {
        format: ImageFormat::Jpeg,
        bytes,
    })
}

#[cfg(test)]
mod tests;
