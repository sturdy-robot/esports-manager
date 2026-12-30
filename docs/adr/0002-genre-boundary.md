<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# 0002. Genre boundary

- **Status:** Accepted
- **Date:** 2026-12-30

## Context

The player will choose a MOBA, an FPS or an RTS. Building all three at once would delay a playable game. Building one carelessly would turn the second into a rewrite.

## Decision

- **MOBA comes first.** FPS and RTS follow once a MOBA season is playable.
- **Each genre is its own crate** (`moba`, later `fps` and `rts`). A genre crate must not depend on another genre.
- **`domain` holds only what all three share:** people, personality, condition, contracts, staff, calendar, practice, scrims, talks, competitions, money.
- A genre owns its roles, skills, content (champions, maps, factions), pre-match step, match engine and match AI.
- `app` picks the genre with an enum and matches on it exhaustively. Adding a genre then fails to compile everywhere that needs a decision.
- **Rules that vary inside a genre are package data.** Map objectives, wave timings, draft order and role sets must not be hard-coded. An old League season without heralds or elder drakes has to be a package, not a code change.
- One save holds one genre.
- Every spec for `domain` answers one question: does this still work for a 1v1 RTS and a 5v5 FPS?

## Alternatives

- **All three genres together.** Three match engines before one playable game.
- **MOBA only, generalize later.** MOBA assumptions would spread through every crate first.
- **A plugin interface for genres.** An enum is simpler, and the compiler checks it.

## Consequences

Some shared ideas will turn out to be MOBA ideas. We'll find those when the second genre starts, and move them.

## Enforcement

- The dependency test from ADR 0001.
- A check fails when a MOBA word such as "champion" or "lane" appears in `domain`.
- Review catches hard-coded map rules.
