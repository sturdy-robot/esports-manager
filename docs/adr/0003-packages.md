<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# 0003. Everything moddable is a package

- **Status:** Proposed
- **Date:** 2026-12-30

## Context

The World Editor and `ofm-cli` were big wins for Openfoot Manager. Its package format was also written by hand in four places, which drifted apart.

## Decision

- **A package** is a folder, or a `.esm` zip of one, with a `manifest.json` and JSON content. The manifest gives its id, version, format version, title, licence, authors, genre and dependencies.
- **The base game is a package,** loaded by the same code as any mod.
- A package can define teams, players, staff, regions, competitions, genre content and rules, translations and images.
- Content has stable text ids, such as `champion:ember_witch`. A later package can replace or extend an earlier one by id.
- **Rust types are the only definition of the format.** JSON Schemas are generated from them. The loader, the CLI and the World Editor use the same types and the same validation.
- **Validation errors name the file, the field and the reason,** in the user's language.
- New Game copies packages into a save. Later package changes don't alter that save.
- The CLI can create, validate and pack a package before the World Editor exists. The editor is part of the desktop app and calls the same use cases.
- Packages contain no scripts.
- The base game is fictional and original. The project never distributes real teams, players, champions or logos.

## Alternatives

- **TOML.** Easier to write by hand, but saving from an editor loses comments.
- **Scripting.** Needs a sandbox and a stable API, and could break determinism. Reopen this when a mod idea can't be expressed as data.

## Consequences

Every new content type needs its Rust type, validation and an example in the base game before it ships.

## Enforcement

- CI regenerates the schemas and fails if they differ.
- CI loads and validates the base package.
- Converting a package type must name every field, so a field that is validated and then ignored doesn't compile. A check bans `..` there.
- Only review can catch real-world names.
