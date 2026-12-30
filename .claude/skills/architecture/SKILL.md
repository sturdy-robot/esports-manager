---
# SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
# SPDX-License-Identifier: GPL-3.0-or-later
name: architecture
description: Decide where code belongs in eSports Manager. Use before adding a module, type, trait or dependency, or when two crates seem to need the same thing.
---

# Where does this code go?

1. Read [ADR 0001](../../../docs/adr/0001-layers-and-crate-boundaries.md) and [ADR 0002](../../../docs/adr/0002-genre-boundary.md).
2. Search for an existing home: `git grep -i <concept>` across `crates/` and `src/`.
3. Pick the innermost crate that can hold it. Ask whether an RTS and an FPS would need the same thing.
4. If it needs storage, files or a window, put a trait in `app` and the implementation in an outer crate.
5. Sketch the public interface first. See "Small interface, hidden details" in [CONTRIBUTING.md](../../../CONTRIBUTING.md).
6. If the answer needs a new crate or a new arrow between crates, stop and propose an ADR.
7. Run `just repo`.
