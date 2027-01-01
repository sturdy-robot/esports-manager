// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/// A colour with its three parts as hexadecimal numbers, such as `#e5203a`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Colour(String);

impl Colour {
    /// Makes a colour, or nothing if the text isn't one. Capital letters become
    /// small, so the same colour is always the same text.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#')?;
        let is_colour = digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit());
        is_colour.then(|| Self(text.to_ascii_lowercase()))
    }

    /// The colour as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::Colour;

    #[test]
    fn a_colour_is_six_hexadecimal_digits() {
        assert_eq!(Colour::new("#e5203a").unwrap().as_str(), "#e5203a");
        assert_eq!(Colour::new("#E5203A"), Colour::new("#e5203a"));
        for wrong in ["", "red", "e5203a", "#e52", "#e5203g", "#e5203a0", "#é203a"] {
            assert_eq!(Colour::new(wrong), None, "{wrong}");
        }
    }
}
