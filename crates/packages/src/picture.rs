// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The pictures of a package.

use std::collections::BTreeMap;
use std::io::Cursor;

use app::{BadPicture, Image, ImageFormat, Reason, Svg};
use image::ImageReader;
use roxmltree::Document;

/// Every picture by its path in the package. One with a problem has no value,
/// so whatever uses it isn't reported too.
pub(crate) type Pictures = BTreeMap<String, Option<Picture>>;

#[derive(Debug, Clone)]
pub(crate) enum Picture {
    Shapes(Svg),
    Pixels(Image),
}

/// The file names of pictures made of pixels end in one of these.
pub(crate) const PIXELS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

/// The formats of pixels that every browser shows.
const READABLE: [(image::ImageFormat, ImageFormat); 3] = [
    (image::ImageFormat::Png, ImageFormat::Png),
    (image::ImageFormat::Jpeg, ImageFormat::Jpeg),
    (image::ImageFormat::WebP, ImageFormat::WebP),
];

/// The biggest picture, in bytes. Every save keeps a copy of all of them.
const MOST_BYTES: u64 = 100 * 1024;

/// The longest side, in pixels.
const MOST_PIXELS: u32 = 512;

const SVG: &str = "http://www.w3.org/2000/svg";

/// Checks the size of a file, which the system knows without reading it.
pub(crate) const fn check_size(bytes: u64) -> Result<(), Reason> {
    if bytes > MOST_BYTES {
        return Err(Reason::Picture(BadPicture::Heavy {
            most: MOST_BYTES / 1024,
        }));
    }
    Ok(())
}

/// Checks that a browser would show this text as a picture.
pub(crate) fn read_shapes(text: String) -> Result<Picture, Reason> {
    let is_svg = |document: Document<'_>| document.root_element().has_tag_name((SVG, "svg"));
    // The parser refuses entities, which could make a small file huge.
    if Document::parse(&text).is_ok_and(is_svg) {
        Ok(Picture::Shapes(Svg(text)))
    } else {
        Err(Reason::Picture(BadPicture::Unknown))
    }
}

/// Reads what the file says about itself. Its name may be wrong.
pub(crate) fn read_pixels(bytes: Vec<u8>) -> Result<Picture, Reason> {
    let format = image::guess_format(&bytes).map_err(|_| Reason::Picture(BadPicture::Unknown))?;
    let (_, kept) = READABLE
        .into_iter()
        .find(|(readable, _)| *readable == format)
        .ok_or(Reason::Picture(BadPicture::Unknown))?;
    // Only the start of the file, because a small one can have huge sides.
    let (width, height) = ImageReader::with_format(Cursor::new(&bytes), format)
        .into_dimensions()
        .map_err(|_| Reason::Picture(BadPicture::Unknown))?;
    if width != height {
        return Err(Reason::Picture(BadPicture::NotSquare { width, height }));
    }
    if width > MOST_PIXELS {
        return Err(Reason::Picture(BadPicture::Large {
            side: width,
            most: MOST_PIXELS,
        }));
    }
    Ok(Picture::Pixels(Image {
        format: kept,
        bytes,
    }))
}
