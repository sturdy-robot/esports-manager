// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Builds the app's window permissions and icons.

use std::env;
use std::error::Error;

use tauri_build::{Attributes, WindowsAttributes};

fn main() -> Result<(), Box<dyn Error>> {
    let mut attributes = Attributes::new();
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        // Tauri gives its Windows manifest to the app only, and the test
        // programs don't start without one. This gives it to both.
        let manifest = format!("{}/windows.manifest", env::var("CARGO_MANIFEST_DIR")?);
        println!("cargo:rerun-if-changed={manifest}");
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{manifest}");
        attributes = attributes.windows_attributes(WindowsAttributes::new_without_app_manifest());
    }
    tauri_build::try_build(attributes)?;
    Ok(())
}
