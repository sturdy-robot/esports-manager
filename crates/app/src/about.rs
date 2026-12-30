// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::Serialize;
use specta::Type;

/// What the game says about itself.
#[derive(Debug, PartialEq, Eq, Serialize, Type)]
pub struct About {
    /// The version of this build, such as `0.1.0`.
    pub version: &'static str,
}

/// Describes this build of the game.
#[must_use]
pub const fn about() -> About {
    About {
        version: env!("CARGO_PKG_VERSION"),
    }
}

#[cfg(test)]
mod tests {
    use super::about;

    #[test]
    fn reports_the_version_of_this_build() {
        assert_eq!(about().version, env!("CARGO_PKG_VERSION"));
    }
}
