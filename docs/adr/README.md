<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Architecture decision records

An ADR records one decision that shapes the codebase: why it came up, what we chose, what it costs, and how we enforce it. Copy [`template.md`](template.md) to start one.

- One decision per ADR. Numbers are sequential and never reused.
- **Proposed** means under discussion. **Accepted** means the maintainer approved it. **Superseded by NNNN** means a later ADR replaced it.
- Don't edit an accepted ADR except to change its status or fix a typo. A changed decision gets a new ADR.
- Every ADR says how a violation gets caught. If only review can catch it, the ADR says so.
- Write one when you add or move a crate boundary, add a dependency other code builds on, change the save or package format, or change a rule in `CONTRIBUTING.md`.

Numbering restarted on 2026-12-30. The ADRs on `backup/rust-rewrite-2026-10` have the same numbers but are not in force.

| # | Title | Status |
|---|---|---|
| 0001 | [Layers and crate boundaries](0001-layers-and-crate-boundaries.md) | Accepted |
| 0002 | [Genre boundary](0002-genre-boundary.md) | Accepted |
| 0003 | [Everything moddable is a package](0003-packages.md) | Accepted |
| 0004 | [One SQLite file per save](0004-sqlite-saves.md) | Accepted |
| 0005 | [Deterministic simulation](0005-deterministic-simulation.md) | Accepted |
| 0006 | [Translatable from the first string](0006-i18n.md) | Accepted |
| 0007 | [Accessible from the first screen](0007-accessibility.md) | Accepted |
| 0008 | [Specs come first and tests point back to them](0008-specs-and-traceability.md) | Accepted |
| 0009 | [Portable by default](0009-portable-data-folder.md) | Accepted |
| 0010 | [Designed for desktop and mobile](0010-desktop-and-mobile.md) | Accepted |
| 0011 | [Start on NVIDIA cards under Linux](0011-linux-graphics.md) | Accepted |
| 0012 | [Calendar dates with jiff](0012-dates.md) | Accepted |
| 0013 | [Random numbers from ChaCha8 streams](0013-random-streams.md) | Accepted |
