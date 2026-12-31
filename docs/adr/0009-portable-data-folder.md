<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# 0009. Portable by default

- **Status:** Accepted
- **Date:** 2026-12-30

## Context

Openfoot Manager is installed and keeps its files in a fixed system folder. We want to unpack this game anywhere, including a USB stick, and move it to another computer with everything in it.

## Decision

- **The game runs from the folder it was unpacked in.** The main downloads need no installer.
- **Everything the game writes goes in one `data` folder** next to the program: saves, settings, packages, logs and the web view's cache.
- **The user can put that folder elsewhere.** The first of these that is set wins:
  1. the `--data-dir` option
  2. the `ESM_DATA_DIR` environment variable
  3. `data_dir` in `esm.ron` next to the program
  4. the `data` folder next to the program
- A relative `data_dir` starts at the program, so both can move together. A mistake in `esm.ron` stops the game, because using another folder would hide the user's saves.
- "Next to the program" means next to what the user sees. For an AppImage that is the downloaded file, and for macOS it is the `.app`.
- **The game never switches folders silently.** If it can't write to the chosen folder, it says so and asks for another. That happens when someone puts it in a protected folder, or when macOS runs a downloaded app from a temporary read-only copy.
- Files inside `data` refer to each other by relative path, so the folder can be moved.
- **Every desktop download includes the CLI.** `esm` is next to the game, so modders can check a package without the source code or Rust. Openfoot Manager's CLI has to be built from source.
- **Every desktop download includes the base world,** as plain files in `worlds/base` next to the game. Modders can read it and copy from it.
- The desktop app and the CLI find the folder with the same code, the `data-folder` crate.
- The web view of macOS can't keep its files in a folder we choose, so there it keeps none.
- **Android and iOS** only allow an app its own private folder, so the game uses that. Users move saves and packages in and out with the system's file picker.

## Alternatives

- **The system folder, with portable mode as an option.** The usual choice, and what the October version did. It hides the user's files by default.
- **An installer.** Can come later for people who prefer one. It would set `data_dir`.

## Consequences

- Replacing the program folder during an update must not touch `data`.
- The game still needs the system's web view. Windows 11 includes it. Linux builds need it bundled or installed.

## Enforcement

- One module resolves the folder. Clippy bans asking the system for its folders anywhere else.
- Tests cover the order above and a folder that can't be written.
- The release build unpacks each desktop download, runs its `esm` on the base package, and fails if that doesn't work.
- The desktop smoke test runs the game from a temporary folder and fails if it writes outside it. Linux libraries also keep shared caches, such as fonts, in their own folders. The test names those.
