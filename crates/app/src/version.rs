// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;
use std::str::FromStr;

/// The version of a package, such as `1.2.0`. A greater one is newer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version([u32; 3]);

/// The text isn't three numbers with dots between them.
#[derive(Debug, PartialEq, Eq)]
pub struct NotAVersion;

impl FromStr for Version {
    type Err = NotAVersion;

    fn from_str(text: &str) -> Result<Self, NotAVersion> {
        let numbers: Vec<u32> = text
            .split('.')
            .map(str::parse)
            .collect::<Result<_, _>>()
            .map_err(|_| NotAVersion)?;
        let version = Self(numbers.try_into().map_err(|_| NotAVersion)?);
        // Rust also reads `+1` and `01`. A version has only one way to be written.
        let is_same = version.to_string() == text;
        is_same.then_some(version).ok_or(NotAVersion)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self([major, minor, patch]) = self;
        write!(formatter, "{major}.{minor}.{patch}")
    }
}

#[cfg(test)]
mod tests {
    use super::{NotAVersion, Version};

    #[test]
    fn a_version_is_three_numbers() {
        let version: Version = "1.20.3".parse().unwrap();
        assert_eq!(version.to_string(), "1.20.3");
        for wrong in [
            "", "1", "1.2", "1.2.3.4", "1.2.x", "v1.2.3", "01.2.3", "+1.2.3", "1.2.", "-1.2.3",
        ] {
            assert_eq!(wrong.parse::<Version>(), Err(NotAVersion), "{wrong}");
        }
    }

    #[test]
    fn a_newer_version_is_greater() {
        let mut versions = ["1.10.0", "1.9.9", "2.0.0", "1.9.10"].map(|text| {
            let version: Version = text.parse().unwrap();
            version
        });
        versions.sort();
        let sorted = versions.map(|version| version.to_string());
        assert_eq!(sorted, ["1.9.9", "1.9.10", "1.10.0", "2.0.0"]);
    }
}
