// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The pictures of a package.

use std::collections::BTreeMap;

use app::{Reason, Svg};
use roxmltree::Document;

/// Every picture by its path in the package. One with a problem has no value,
/// so whatever uses it isn't reported too.
pub(crate) type Pictures = BTreeMap<String, Option<Svg>>;

/// The biggest picture, in kilobytes. Every save keeps a copy of all of them.
const MOST: usize = 100;

const SVG: &str = "http://www.w3.org/2000/svg";

/// Checks that a browser would show this text as a picture.
pub(crate) fn read(text: String) -> Result<Svg, Reason> {
    if text.len() > MOST * 1024 {
        return Err(Reason::BigPicture { most: MOST });
    }
    let is_svg = |document: Document<'_>| document.root_element().has_tag_name((SVG, "svg"));
    // The parser refuses entities, which could make a small file huge.
    if Document::parse(&text).is_ok_and(is_svg) {
        Ok(Svg(text))
    } else {
        Err(Reason::NotAPicture)
    }
}
