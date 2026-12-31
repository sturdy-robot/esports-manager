// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Cursor;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageEncoder, ImageFormat as Written, Rgb, RgbImage, Rgba, RgbaImage};

use super::{BadPhoto, Measured, Part, Photo, cut_photo, measure, open_photo, read_cut};
use crate::{Image, ImageFormat};

const RED: Rgb<u8> = Rgb([220, 30, 30]);
const BLUE: Rgb<u8> = Rgb([30, 30, 220]);

/// Red on the left and blue on the right.
fn two_halves(width: u32, height: u32) -> RgbImage {
    RgbImage::from_fn(width, height, |x, _| if x < width / 2 { RED } else { BLUE })
}

fn written(picture: impl Into<DynamicImage>, format: Written) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    picture.into().write_to(&mut bytes, format).unwrap();
    bytes.into_inner()
}

fn png(width: u32, height: u32) -> String {
    STANDARD.encode(written(two_halves(width, height), Written::Png))
}

/// A photo from a phone held upright. Its pixels lie on their side, and it says
/// how to turn them and where it was taken.
fn from_a_phone(picture: &RgbImage) -> Vec<u8> {
    #[rustfmt::skip]
    let hidden = [
        // Little-endian numbers, and a first list of two entries.
        b'I', b'I', 42, 0, 8, 0, 0, 0, 2, 0,
        // The orientation: turn it a quarter to the right.
        0x12, 0x01, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0,
        // The place has its own list, at byte 38.
        0x25, 0x88, 4, 0, 1, 0, 0, 0, 38, 0, 0, 0,
        0, 0, 0, 0,
        // One entry: north.
        1, 0, 1, 0, 2, 0, 2, 0, 0, 0, b'N', 0, 0, 0,
        0, 0, 0, 0,
    ];
    let mut bytes = Vec::new();
    let mut encoder = JpegEncoder::new(&mut bytes);
    encoder.set_exif_metadata(hidden.to_vec()).unwrap();
    picture.write_with_encoder(encoder).unwrap();
    bytes
}

fn has_hidden_data(bytes: &[u8]) -> bool {
    bytes.windows(4).any(|four| four == b"Exif")
}

fn pixels(address: &str) -> (Vec<u8>, RgbImage) {
    let image = Image::from_address(address, ImageFormat::Jpeg).unwrap();
    let picture = image::load_from_memory(&image.bytes).unwrap().into_rgb8();
    (image.bytes, picture)
}

/// A JPEG changes every colour a little.
fn is_close(pixel: Rgb<u8>, colour: Rgb<u8>) -> bool {
    let pairs = pixel.0.into_iter().zip(colour.0);
    pairs
        .into_iter()
        .all(|(one, other)| one.abs_diff(other) < 12)
}

// spec: GAME-012
#[test]
fn a_large_photo_becomes_a_small_picture_without_its_place() {
    let bytes = from_a_phone(&two_halves(4000, 3000));
    assert!(has_hidden_data(&bytes));
    let file = STANDARD.encode(bytes);

    let photo = open_photo(&file).unwrap();
    // It stands upright now, and red is at the top.
    assert_eq!((photo.width, photo.height), (3000, 4000));
    assert!(!photo.is_small);
    let (_, preview) = pixels(&photo.preview);
    assert_eq!(preview.dimensions(), (720, 960));
    assert!(is_close(*preview.get_pixel(360, 100), RED));
    assert!(is_close(*preview.get_pixel(360, 860), BLUE));

    let part = Part {
        left: 1000,
        top: 1500,
        side: 1000,
    };
    let (bytes, cut) = pixels(&cut_photo(&file, part).unwrap());
    assert_eq!(cut.dimensions(), (512, 512));
    assert!(is_close(*cut.get_pixel(256, 100), RED));
    assert!(is_close(*cut.get_pixel(256, 412), BLUE));
    assert!(!has_hidden_data(&bytes));
}

// spec: GAME-013
#[test]
fn a_small_picture_is_not_enlarged() {
    let file = png(200, 200);
    let photo = open_photo(&file).unwrap();
    let (_, preview) = pixels(&photo.preview);
    assert_eq!(preview.dimensions(), (200, 200));
    assert!(photo.is_small);
    let whole = Part {
        left: 0,
        top: 0,
        side: 200,
    };
    let (_, cut) = pixels(&cut_photo(&file, whole).unwrap());
    assert_eq!(cut.dimensions(), (200, 200));
}

#[test]
fn only_a_short_side_makes_a_picture_small() {
    let is_small = |width, height| open_photo(&png(width, height)).unwrap().is_small;
    assert!(is_small(255, 400));
    assert!(!is_small(256, 400));
}

// spec: GAME-014
#[test]
fn a_picture_that_cannot_be_used_says_why() {
    let text = STANDARD.encode("This is not a picture.");
    assert_eq!(open_photo(&text), Err(BadPhoto::Unknown));
    assert_eq!(open_photo(""), Err(BadPhoto::Unknown));
    assert_eq!(open_photo("not base64!"), Err(BadPhoto::Unknown));

    let small = BadPhoto::Small { least: 128 };
    assert_eq!(open_photo(&png(100, 100)), Err(small));
    assert_eq!(open_photo(&png(400, 127)), Err(small));
    assert!(open_photo(&png(400, 128)).is_ok());

    let mut cut_off = written(two_halves(200, 200), Written::Png);
    cut_off.truncate(cut_off.len() / 2);
    let cut_off = STANDARD.encode(cut_off);
    assert_eq!(open_photo(&cut_off), Err(BadPhoto::Damaged));
}

// spec: GAME-014
#[test]
fn a_file_over_20_megabytes_is_refused() {
    let heavy = Err(BadPhoto::Heavy { most: 20 });
    let most = 20 * 1024 * 1024;
    assert_eq!(open_photo(&STANDARD.encode(vec![0; most + 1])), heavy);
    assert_eq!(open_photo(&STANDARD.encode(vec![0; most + 99])), heavy);
    // This one is only no picture.
    let file = STANDARD.encode(vec![0; most]);
    assert_eq!(open_photo(&file), Err(BadPhoto::Unknown));
}

/// The first bytes of a PNG file, which say how large it is.
fn start_of_png(width: u32, height: u32) -> String {
    let mut bytes = written(RgbImage::new(1, 1), Written::Png);
    bytes[16..20].copy_from_slice(&width.to_be_bytes());
    bytes[20..24].copy_from_slice(&height.to_be_bytes());
    let mut check = u32::MAX;
    for byte in &bytes[12..29] {
        check ^= u32::from(*byte);
        for _ in 0..8 {
            check = (check >> 1) ^ (0xEDB8_8320 * (check & 1));
        }
    }
    bytes[29..33].copy_from_slice(&(!check).to_be_bytes());
    STANDARD.encode(bytes)
}

// spec: GAME-014
#[test]
fn a_picture_over_50_megapixels_is_refused_before_its_pixels_are_read() {
    let large = Err(BadPhoto::Large { most: 50 });
    assert_eq!(open_photo(&start_of_png(10_000, 5_001)), large);
    // The product of these two only fits in 64 bits.
    assert_eq!(open_photo(&start_of_png(66_000, 66_000)), large);
    // This one has none of its pixels.
    let file = start_of_png(10_000, 5_000);
    assert_eq!(open_photo(&file), Err(BadPhoto::Damaged));
}

#[test]
fn a_part_must_be_inside_the_picture() {
    let file = png(400, 300);
    let cut = |left, top, side| cut_photo(&file, Part { left, top, side });
    assert!(cut(272, 172, 128).is_ok());
    assert!(cut(100, 0, 300).is_ok());
    for (left, top, side) in [
        (0, 0, 127),
        (273, 0, 128),
        (0, 173, 128),
        (0, 0, 301),
        (u32::MAX, 0, 128),
    ] {
        let refused = cut(left, top, side);
        assert_eq!(refused, Err(BadPhoto::NoSuchPart), "{left} {top} {side}");
    }
}

/// A JPEG has no transparent pixels, and black would hide dark hair.
#[test]
fn a_transparent_picture_stands_before_the_wall_of_the_drawn_ones() {
    let clear = RgbaImage::from_pixel(200, 200, Rgba([255, 0, 0, 0]));
    let file = STANDARD.encode(written(clear, Written::Png));
    let photo = open_photo(&file).unwrap();
    let whole = Part {
        left: 0,
        top: 0,
        side: 200,
    };
    for address in [photo.preview, cut_photo(&file, whole).unwrap()] {
        let (_, picture) = pixels(&address);
        assert!(is_close(*picture.get_pixel(100, 100), Rgb([43, 47, 55])));
    }
}

#[test]
fn every_readable_format_is_measured() {
    for (written_as, format) in [
        (Written::Png, ImageFormat::Png),
        (Written::Jpeg, ImageFormat::Jpeg),
        (Written::WebP, ImageFormat::WebP),
    ] {
        let expected = Measured {
            format,
            width: 9,
            height: 5,
        };
        assert_eq!(
            measure(&written(two_halves(9, 5), written_as)),
            Some(expected)
        );
    }
    assert_eq!(measure(b"GIF89a"), None);
}

#[test]
fn only_a_picture_that_was_cut_is_read_back() {
    let file = png(600, 600);
    let part = |side| Part {
        left: 0,
        top: 0,
        side,
    };
    for side in [128, 600] {
        let address = cut_photo(&file, part(side)).unwrap();
        assert_eq!(read_cut(&address).unwrap().address(), address);
    }
    let address = |width, height, format| {
        let bytes = written(two_halves(width, height), format);
        format!("data:image/jpeg;base64,{}", STANDARD.encode(bytes))
    };
    assert!(read_cut(&address(200, 200, Written::Jpeg)).is_some());
    for (width, height, format) in [
        (127, 127, Written::Jpeg),
        (513, 513, Written::Jpeg),
        (200, 199, Written::Jpeg),
        (200, 200, Written::Png),
    ] {
        assert_eq!(read_cut(&address(width, height, format)), None);
    }
    let Photo { preview, .. } = open_photo(&png(400, 300)).unwrap();
    assert_eq!(read_cut(&preview), None);
    assert_eq!(read_cut("picture:coach_1"), None);
    assert_eq!(read_cut("data:image/jpeg;base64,!"), None);
}
