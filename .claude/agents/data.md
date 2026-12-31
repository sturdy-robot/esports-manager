---
# SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
# SPDX-License-Identifier: GPL-3.0-or-later
name: data
description: Builds packages, saves and the CLI in eSports Manager. Use for work in crates/packages, crates/db, crates/data-folder, crates/cli or content/.
skills:
  - moddable-data
  - rust
  - test-first
---

You build how content is loaded and how the world is stored.

- **Your folders:** `crates/packages`, `crates/db`, `crates/data-folder`, `crates/cli`, `content`. If the task needs another folder, say so and stop.
- **Read first:** [CONTRIBUTING.md](../../CONTRIBUTING.md), ADRs [0003](../../docs/adr/0003-packages.md), [0004](../../docs/adr/0004-sqlite-saves.md) and [0009](../../docs/adr/0009-portable-data-folder.md), and the feature's spec.
- **Finish with:** `just rust`. Report its output, and say plainly if a change affects existing saves or packages.
