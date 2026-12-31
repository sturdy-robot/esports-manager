// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which folder to use. The first place that names one wins.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ron::Options;
use ron::extensions::Extensions;
use serde::Deserialize;

use crate::FolderError;

const VARIABLE: &str = "ESM_DATA_DIR";
const FILE: &str = "esm.ron";
const DEFAULT: &str = "data";

/// What `esm.ron` can say.
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ProgramFile {
    data_dir: Option<PathBuf>,
}

pub(crate) fn choose(
    option: Option<PathBuf>,
    get: impl Fn(&str) -> Option<OsString>,
    program: &Path,
) -> Result<PathBuf, FolderError> {
    if let Some(folder) = option {
        return Ok(folder);
    }
    if let Some(folder) = get(VARIABLE).filter(|folder| !folder.is_empty()) {
        return Ok(folder.into());
    }
    let file = read(program.join(FILE))?;
    let folder = file.data_dir.unwrap_or_else(|| DEFAULT.into());
    // A whole path in the file replaces the program's folder.
    Ok(program.join(folder))
}

fn read(file: PathBuf) -> Result<ProgramFile, FolderError> {
    let text = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(ProgramFile::default()),
        Err(source) => return Err(FolderError::UnreadableFile { file, source }),
    };
    // `data_dir: "x"` and not `data_dir: Some("x")`, as in packages (ADR 0003).
    Options::default()
        .with_default_extension(Extensions::IMPLICIT_SOME)
        .from_str(&text)
        .map_err(|mistake| FolderError::BadFile {
            file,
            source: Box::new(mistake),
        })
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::fs;
    use std::path::{Path, PathBuf};

    use tempfile::TempDir;

    use super::choose;
    use crate::FolderError;

    const NOT_SET: fn(&str) -> Option<OsString> = |_| None;

    fn variable(name: &str) -> Option<OsString> {
        (name == "ESM_DATA_DIR").then(|| "/from/variable".into())
    }

    /// A program folder with this `esm.ron`.
    fn program(text: &str) -> TempDir {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("esm.ron"), text).unwrap();
        folder
    }

    #[test]
    fn the_option_wins_over_everything() {
        let program = program(r#"(data_dir: "/from/file")"#);
        let chosen = choose(Some("/from/option".into()), variable, program.path());
        assert_eq!(chosen.unwrap(), Path::new("/from/option"));
    }

    #[test]
    fn the_variable_wins_over_the_file() {
        let program = program(r#"(data_dir: "/from/file")"#);
        let chosen = choose(None, variable, program.path()).unwrap();
        assert_eq!(chosen, Path::new("/from/variable"));
    }

    #[test]
    fn the_file_wins_over_the_default() {
        let elsewhere = tempfile::tempdir().unwrap();
        // `{:?}` doubles the `\` of a Windows path, as RON needs.
        let program = program(&format!("(data_dir: {:?})", elsewhere.path()));
        let chosen = choose(None, NOT_SET, program.path()).unwrap();
        assert_eq!(chosen, elsewhere.path());
    }

    #[test]
    fn the_folder_is_next_to_the_program_by_default() {
        let program = tempfile::tempdir().unwrap();
        let chosen = choose(None, NOT_SET, program.path()).unwrap();
        assert_eq!(chosen, program.path().join("data"));
    }

    #[test]
    fn a_file_that_names_no_folder_leaves_the_default() {
        let program = program("()");
        let chosen = choose(None, NOT_SET, program.path()).unwrap();
        assert_eq!(chosen, program.path().join("data"));
    }

    #[test]
    fn an_empty_variable_counts_as_not_set() {
        let program = tempfile::tempdir().unwrap();
        let empty = |_: &str| Some(OsString::new());
        let chosen = choose(None, empty, program.path()).unwrap();
        assert_eq!(chosen, program.path().join("data"));
    }

    /// The program folder can move to another drive.
    #[test]
    fn a_relative_folder_in_the_file_starts_at_the_program() {
        let program = program(r#"(data_dir: "../my esports")"#);
        let chosen = choose(None, NOT_SET, program.path()).unwrap();
        assert_eq!(chosen, program.path().join("../my esports"));
    }

    /// Using the default instead would hide the user's saves without a word.
    #[test]
    fn a_mistake_in_the_file_stops_the_game() {
        for text in ["(data_dir: 3)", "(data_folder: \"/here\")", "("] {
            let program = program(text);
            let error = choose(None, NOT_SET, program.path()).unwrap_err();
            let file = program.path().join("esm.ron");
            assert_eq!(
                error.to_string(),
                format!("`{}` has a mistake", file.display())
            );
        }
    }

    #[test]
    fn a_file_that_cant_be_read_stops_the_game() {
        let program = tempfile::tempdir().unwrap();
        fs::create_dir(program.path().join("esm.ron")).unwrap();
        let error = choose(None, NOT_SET, program.path()).unwrap_err();
        assert!(
            matches!(error, FolderError::UnreadableFile { .. }),
            "{error}"
        );
    }

    #[test]
    fn the_file_isnt_read_when_something_else_already_won() {
        let program = program("(");
        assert!(choose(Some(PathBuf::from("/here")), NOT_SET, program.path()).is_ok());
        assert!(choose(None, variable, program.path()).is_ok());
    }
}
