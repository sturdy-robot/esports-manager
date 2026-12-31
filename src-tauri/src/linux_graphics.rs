// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Keeps the window from crashing or staying blank on NVIDIA cards (ADR 0011).

use std::env;
use std::ffi::OsString;
use std::io;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;

/// Exists while NVIDIA's own driver is loaded. The open source `nouveau` driver
/// doesn't have the problem.
const NVIDIA_DRIVER: &str = "/sys/module/nvidia";

const CHOICE: &str = "ESM_GRAPHICS";
/// Marks a program that was started again, so it can never do that twice.
const RESTARTED: &str = "ESM_RESTARTED";
/// Stops the crash on Wayland. The graphics card still does the drawing.
const SYNC_OFF: &str = "__NV_DISABLE_EXPLICIT_SYNC";
/// Works almost everywhere, but can be slower and can't blur.
const DMABUF_OFF: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";
/// Someone who set one of these has already chosen how to draw.
const ALREADY_CHOSEN: [&str; 4] = [
    SYNC_OFF,
    DMABUF_OFF,
    "WEBKIT_DISABLE_COMPOSITING_MODE",
    "WEBKIT_DMABUF_RENDERER_FORCE_SHM",
];

/// Starts the program again if this computer needs a variable set.
///
/// The driver and `WebKitGTK` read it from the environment, and changing the
/// environment of a running program is unsafe code. This must come before
/// anything else, because the program loses all it has done so far.
pub(crate) fn prepare() -> io::Result<()> {
    if env::var_os(RESTARTED).is_some() {
        return Ok(());
    }
    let nvidia = Path::new(NVIDIA_DRIVER).exists();
    match missing_variable(nvidia, |name| env::var_os(name))? {
        Some(name) => Err(Command::new(env::current_exe()?)
            .args(env::args_os().skip(1))
            .env(name, "1")
            .env(RESTARTED, "1")
            .exec()),
        None => Ok(()),
    }
}

fn missing_variable(
    nvidia: bool,
    get: impl Fn(&str) -> Option<OsString>,
) -> io::Result<Option<&'static str>> {
    if ALREADY_CHOSEN.iter().any(|name| get(name).is_some()) {
        return Ok(None);
    }
    let choice = get(CHOICE).unwrap_or_default();
    match choice.to_string_lossy().as_ref() {
        "" | "auto" if nvidia && uses_wayland(&get) => Ok(Some(SYNC_OFF)),
        "" | "auto" if nvidia => Ok(Some(DMABUF_OFF)),
        "" | "auto" | "off" => Ok(None),
        "safe" => Ok(Some(DMABUF_OFF)),
        other => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{CHOICE} is `{other}`, but it must be auto, safe or off"),
        )),
    }
}

/// GTK follows `GDK_BACKEND` first, which some `AppImage`s set, and then prefers Wayland.
fn uses_wayland(get: impl Fn(&str) -> Option<OsString>) -> bool {
    let backends = get("GDK_BACKEND").unwrap_or_default();
    match backends.to_string_lossy().split(',').next() {
        Some("wayland") => true,
        Some("x11") => false,
        _ => get("WAYLAND_DISPLAY").is_some_and(|name| !name.is_empty()),
    }
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::ffi::OsString;
    use std::process::Command;

    use super::{missing_variable, prepare};

    const SYNC_OFF: &str = "__NV_DISABLE_EXPLICIT_SYNC";
    const DMABUF_OFF: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";
    const WAYLAND: (&str, &str) = ("WAYLAND_DISPLAY", "wayland-0");
    const X11: (&str, &str) = ("DISPLAY", ":0");

    fn chosen(nvidia: bool, variables: &[(&str, &str)]) -> Option<&'static str> {
        missing_variable(nvidia, lookup(variables)).unwrap()
    }

    fn lookup(variables: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        move |name| {
            let (_, value) = variables.iter().find(|(key, _)| *key == name)?;
            Some(value.into())
        }
    }

    #[test]
    fn other_cards_are_left_alone() {
        assert_eq!(chosen(false, &[WAYLAND, X11]), None);
        assert_eq!(chosen(false, &[X11]), None);
    }

    #[test]
    fn nvidia_on_wayland_keeps_the_fast_path() {
        assert_eq!(chosen(true, &[WAYLAND, X11]), Some(SYNC_OFF));
    }

    #[test]
    fn nvidia_on_x11_avoids_the_blank_window() {
        assert_eq!(chosen(true, &[X11]), Some(DMABUF_OFF));
        assert_eq!(
            chosen(true, &[("WAYLAND_DISPLAY", ""), X11]),
            Some(DMABUF_OFF)
        );
    }

    #[test]
    fn the_display_gtk_was_told_to_use_wins() {
        let on = |backend| chosen(true, &[("GDK_BACKEND", backend), WAYLAND, X11]);
        assert_eq!(on("x11"), Some(DMABUF_OFF));
        assert_eq!(on("x11,wayland"), Some(DMABUF_OFF));
        assert_eq!(on("wayland,x11"), Some(SYNC_OFF));
        assert_eq!(on("*"), Some(SYNC_OFF));
        assert_eq!(
            chosen(true, &[("GDK_BACKEND", "wayland"), X11]),
            Some(SYNC_OFF)
        );
    }

    #[test]
    fn the_user_can_choose_the_safe_path_or_none() {
        assert_eq!(
            chosen(false, &[("ESM_GRAPHICS", "safe"), WAYLAND]),
            Some(DMABUF_OFF)
        );
        assert_eq!(chosen(true, &[("ESM_GRAPHICS", "off"), WAYLAND]), None);
        assert_eq!(
            chosen(true, &[("ESM_GRAPHICS", "auto"), WAYLAND]),
            Some(SYNC_OFF)
        );
        assert_eq!(
            chosen(true, &[("ESM_GRAPHICS", ""), WAYLAND]),
            Some(SYNC_OFF)
        );
    }

    #[test]
    fn an_unknown_choice_is_refused_with_the_valid_ones() {
        let error = missing_variable(true, lookup(&[("ESM_GRAPHICS", "fast"), WAYLAND]))
            .unwrap_err()
            .to_string();
        assert_eq!(
            error,
            "ESM_GRAPHICS is `fast`, but it must be auto, safe or off"
        );
    }

    #[test]
    fn a_variable_that_is_already_set_is_never_changed() {
        for name in [
            SYNC_OFF,
            DMABUF_OFF,
            "WEBKIT_DISABLE_COMPOSITING_MODE",
            "WEBKIT_DMABUF_RENDERER_FORCE_SHM",
        ] {
            assert_eq!(chosen(true, &[(name, "0"), WAYLAND]), None, "{name}");
            assert_eq!(
                chosen(true, &[(name, "1"), ("ESM_GRAPHICS", "safe")]),
                None,
                "{name}"
            );
        }
    }

    /// Does its work only inside the processes that the next tests start.
    #[test]
    fn restarted_program() {
        if env::var_os("ESM_TEST_RESTART").is_some() {
            prepare().unwrap();
            let value = env::var(DMABUF_OFF).unwrap_or_default();
            println!("{DMABUF_OFF}={value}");
        }
    }

    #[test]
    fn the_program_starts_again_with_the_variable_and_its_arguments() {
        let text = start(&[("ESM_GRAPHICS", "safe")]);
        assert!(text.contains(&format!("{DMABUF_OFF}=1")), "{text}");
        assert!(text.contains("1 passed"), "{text}");
    }

    #[test]
    fn the_program_never_starts_again_twice() {
        let text = start(&[("ESM_GRAPHICS", "safe"), ("ESM_RESTARTED", "1")]);
        assert!(text.contains(&format!("{DMABUF_OFF}=\n")), "{text}");
    }

    /// Runs only `restarted_program`, and returns what it printed.
    fn start(variables: &[(&str, &str)]) -> String {
        let output = Command::new(env::current_exe().unwrap())
            .args(["--exact", "linux_graphics::tests::restarted_program"])
            .arg("--nocapture")
            .env("ESM_TEST_RESTART", "1")
            .env_remove(SYNC_OFF)
            .env_remove(DMABUF_OFF)
            .envs(variables.iter().copied())
            .output()
            .unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(output.status.success(), "{text}");
        text
    }
}
