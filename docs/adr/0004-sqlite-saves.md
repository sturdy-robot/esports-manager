<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# 0004. One SQLite file per save

- **Status:** Accepted
- **Date:** 2026-12-30

## Context

A save grows for years of matches, statistics and news. Openfoot Manager kept the whole world in memory and wrote it with hand-written SQL, so one new field meant five edits.

## Decision

- Each save is one SQLite file, and that file is the only copy of the world. We load what a use case needs, not everything.
- Finishing a turn is one transaction. If any part fails, the whole turn rolls back.
- **Diesel** checks queries at compile time. It must not appear outside `db`.
- `domain` never sees a database row. `db` converts at its edge.
- No JSON inside columns for game data.
- **Migrations use `diesel_migrations`.** They are plain SQL files built into the game. Each save records which ones have run, so opening an old save runs only the missing ones, after copying the file as a backup.
- Each migration has a test that opens a save made by the previous version. A released migration is never edited. A fix is a new migration.
- SQLite is bundled, so every platform runs the same version.

## Alternatives

- **The world in memory, saved as a snapshot.** Simple at first, but history has no size limit.
- **sqlx or SeaORM.** Both are async, and our game code is not.
- **Hand-written SQL.** The problem described above.

## Consequences

A new stored field needs a migration and a mapping. Screens can query only what they show.

## Enforcement

- The dependency test bans Diesel outside `db`.
- Migration tests run in CI.
- Lints ban catch-all `match` arms, so a new enum value can't be silently misread.
