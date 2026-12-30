<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# 0005. Deterministic simulation

- **Status:** Proposed
- **Date:** 2026-12-30

## Context

Without repeatable results we can't replay a match, reproduce a bug from a save, or write exact tests. The user also makes decisions during a match, so repeatability has to include them.

## Decision

- The same save, seed and decisions always give the same world, on every operating system.
- Each use of randomness gets its own stream, derived from the save's seed and a label such as `match:<id>`. A new feature must not shift another feature's results.
- Game code receives a random generator. It never creates one.
- Game code never reads the system clock.
- A match is a function of its starting state, its seed and the list of user decisions. A replay runs it again.
- **One engine per genre plays every match:** official, scrim, watched or instant.
- Playback speed changes only what the user sees.
- Collections whose order can affect a result are ordered.

## Alternatives

- **One shared random generator.** Any new draw would change every later result.
- **A faster second engine for AI matches.** Two engines drift apart. If speed is a problem, we make the one engine faster.

## Consequences

Whole matches can be snapshot-tested. Changing the random algorithm or a label breaks old saves and needs an ADR.

## Enforcement

- Lints ban the system clock, global randomness, `HashMap` and `HashSet` outside adapters.
- Tests run the same seed twice in separate processes and compare every event.
