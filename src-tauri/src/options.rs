// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the user can write after the program's name.

use std::path::PathBuf;

/// eSports Manager
#[derive(Debug, clap::Parser)]
#[command(version)]
pub(crate) struct Options {
    /// The folder for saves, settings and everything else the game writes.
    #[arg(long, value_name = "FOLDER")]
    pub(crate) data_dir: Option<PathBuf>,
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use clap::Parser;

    use super::Options;

    #[test]
    fn the_user_can_name_the_data_folder() {
        let options = Options::try_parse_from(["esports-manager", "--data-dir", "saves"]);
        let folder = options.unwrap().data_dir;
        assert_eq!(folder.as_deref(), Some(Path::new("saves")));
    }

    #[test]
    fn no_option_is_needed() {
        let options = Options::try_parse_from(["esports-manager"]).unwrap();
        assert_eq!(options.data_dir, None);
    }

    /// A misspelled option must not start the game with another folder.
    #[test]
    fn an_unknown_option_is_refused() {
        assert!(Options::try_parse_from(["esports-manager", "--datadir", "saves"]).is_err());
    }
}
