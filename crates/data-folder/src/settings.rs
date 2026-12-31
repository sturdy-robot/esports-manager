// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The settings file (docs/specs/settings.md).

use std::fs;
use std::io::{self, ErrorKind, Write};

use app::{NotSaved, OvrLook, Settings, SettingsStore, ThemeChoice, Unreadable};
use ron::ser::PrettyConfig;
use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

use crate::{DataFolder, ron_options};

const FILE: &str = "settings.ron";
const BROKEN: &str = "settings.broken.ron";

/// What the file can say. Every field can be missing, and a field from a newer
/// version of the game is ignored.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct SettingsFile {
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<String>,
    theme: ThemeChoice,
    ovr_look: OvrLook,
}

impl SettingsStore for DataFolder {
    fn read(&self) -> Result<Option<Settings>, Unreadable> {
        let text = match fs::read_to_string(self.0.join(FILE)) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(Unreadable),
        };
        let SettingsFile {
            language,
            theme,
            ovr_look,
        } = ron_options().from_str(&text).map_err(|_| Unreadable)?;
        Ok(Some(Settings {
            language,
            theme,
            ovr_look,
        }))
    }

    fn put_aside(&self) -> String {
        let renamed = fs::rename(self.0.join(FILE), self.0.join(BROKEN));
        if renamed.is_ok() { BROKEN } else { FILE }.to_owned()
    }

    fn save(&self, settings: Settings) -> Result<(), NotSaved> {
        let Settings {
            language,
            theme,
            ovr_look,
        } = settings;
        let file = SettingsFile {
            language,
            theme,
            ovr_look,
        };
        let text = ron_options()
            // The data folder can move to another system (ADR 0009), so the
            // file is the same on all of them.
            .to_string_pretty(&file, PrettyConfig::default().new_line("\n"))
            .map_err(|_| NotSaved::Refused)?;
        self.replace(FILE, &text).map_err(|error| why(&error))
    }
}

impl DataFolder {
    /// Writes a new file and then swaps it in, so a crash can't leave half.
    fn replace(&self, name: &str, text: &str) -> io::Result<()> {
        let mut file = NamedTempFile::new_in(&self.0)?;
        writeln!(file, "{text}")?;
        file.as_file().sync_all()?;
        file.persist(self.0.join(name))?;
        Ok(())
    }
}

fn why(error: &io::Error) -> NotSaved {
    if matches!(
        error.kind(),
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded
    ) {
        NotSaved::Full
    } else {
        NotSaved::Refused
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Error, ErrorKind};

    use app::NotSaved;

    use super::why;

    #[test]
    fn a_full_disk_has_its_own_reason() {
        assert_eq!(why(&Error::from(ErrorKind::StorageFull)), NotSaved::Full);
        assert_eq!(why(&Error::from(ErrorKind::QuotaExceeded)), NotSaved::Full);
        let refused = Error::from(ErrorKind::PermissionDenied);
        assert_eq!(why(&refused), NotSaved::Refused);
    }
}
