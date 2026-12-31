<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# 0001. Layers and crate boundaries

- **Status:** Accepted
- **Date:** 2026-12-30

## Context

Openfoot Manager and an earlier attempt at this game put rules in Tauri commands, recomputed them in the frontend, and grew one struct that knew everything. We want each part small enough to read, test and replace alone.

## Decision

Dependencies point inward. A crate may use only the crates listed for it.

```
domain     what every esport shares: people, calendar, teams, competitions
           uses nothing
moba       the first genre: roles, champions, draft, match engine
           uses domain
app        use cases, ports (traits), and the views screens show
           uses domain, moba
packages   reads and validates content packages
           uses domain, moba, app
db         stores saves in SQLite
           uses domain, moba, app
data-folder
           finds the folder for everything the game writes (ADR 0009), and keeps
           the settings in it
           uses app
cli        plays, scripts and benchmarks the game without a window
           uses app, packages, db, data-folder
src-tauri  the desktop app
           uses app, packages, db, data-folder
src        the React interface, talks only to src-tauri
```

1. `domain` and genre crates must not do IO or depend on a database, UI or async runtime.
2. Use cases live only in `app`. The CLI and the desktop app translate input, call one use case, and translate the result.
3. The CLI and the desktop app are both built from the start, so nothing useful can hide inside a Tauri command.
4. Each concept has one home. When two crates need it, move it to the innermost crate both can use.
5. React renders. It must not compute a game value. Each screen calls one query that returns exactly what the screen shows.
6. TypeScript types and command calls are generated from Rust. Nobody writes them by hand.

## Alternatives

- **One crate with modules.** Less setup, but the compiler wouldn't stop a wrong dependency.
- **One crate for all genres.** Genres could then use each other's internals. See ADR 0002.

## Consequences

A feature touches several crates. In return the rules can be tested with no database and no window.

## Enforcement

- A test reads `cargo metadata` and fails on a dependency not listed here.
- CI regenerates the TypeScript bindings and fails if they differ. A lint bans calling Tauri directly.
- Only review can catch a game rule written in an adapter or in React.
