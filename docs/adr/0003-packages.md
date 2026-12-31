<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# 0003. Everything moddable is a package

- **Status:** Accepted
- **Date:** 2026-12-30

## Context

The World Editor and `ofm-cli` were big wins for Openfoot Manager. Its package format was also written by hand in four places, which drifted apart.

## Decision

- **A package** is a folder, or a `.esm` zip of one, with a `manifest.ron` and [RON](https://github.com/ron-rs/ron) content files. The manifest gives its id, version, format version, title, licence, authors, genre and dependencies.
- **The base game is a package,** loaded by the same code as any mod.
- A package can define teams, players, staff, regions, competitions, genre content and rules, translations and images.
- Content has stable text ids, such as `champion:ember_witch`. A later package replaces a thing of an earlier one by using its id.
- **A file says what it holds.** Its name and folder don't matter, and it can have one thing or many. The [packages spec](../specs/packages.md) has the details.
- **RON fits this game's rules.** It has comments and trailing commas, and it writes a Rust enum directly, so a map objective can say `respawn: Every(360)` or `respawn: Never`.
- The loader turns on RON's `implicit_some`, so modders write `nickname: "Ash"` and not `nickname: Some("Ash")`.
- **Rust types are the only definition of the format.** The loader, the CLI and the World Editor use the same types and the same validation. The format reference for modders is generated from those types.
- React never reads RON. The World Editor asks Rust to load and save it.
- **Validation errors name the file, the line, the field and the reason,** in the user's language.
- New Game copies packages into a save. Later package changes don't alter that save.
- The CLI can create, validate and pack a package before the World Editor exists. The editor is part of the desktop app and calls the same use cases.
- Packages contain no scripts.
- The base game is fictional and original. The project never distributes real teams, players, champions or logos.

## Alternatives

- **JSON.** Every tool reads it, and JSON Schema gives autocompletion in most editors. It has no comments, and enums with data are awkward to write.
- **TOML.** Fine for settings, but deeply nested content is hard to read.
- **Scripting.** Needs a sandbox and a stable API, and could break determinism. Reopen this when a mod idea can't be expressed as data.

## Consequences

- Every new content type needs its Rust type, validation and an example in the base game before it ships.
- RON is less known than JSON, and few tools outside Rust read it. Modders rely on our reference, the CLI's `validate` command and the World Editor instead of editor autocompletion.
- Saving a file from the World Editor removes its comments. The editor must warn before it does that.

## Enforcement

- CI regenerates the format reference and fails if it differs.
- CI loads and validates the base package.
- Converting a package type must name every field, so a field that is validated and then ignored doesn't compile. A check bans `..` there.
- Only review can catch real-world names.
