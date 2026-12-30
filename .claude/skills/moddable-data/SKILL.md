---
# SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
# SPDX-License-Identifier: GPL-3.0-or-later
name: moddable-data
description: Add or change content or rules that packages can define in eSports Manager. Use for package types, RON files, the loader, or when a game value is about to be hard-coded.
---

# Moddable data

1. Read [ADR 0003](../../../docs/adr/0003-packages.md).
2. Decide whether the value is data. If another season, league or mod could want a different one, it is.
3. Add the Rust type. Its doc comments become the modders' reference.
4. Validate it, and write one test for each way it can be wrong. Check that the error names the file, line, field and reason.
5. Add a real example to the base game.
6. Make sure the game uses every field you added.
7. If saves store it, read [ADR 0004](../../../docs/adr/0004-sqlite-saves.md) and add a migration.
