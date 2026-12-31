<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# 0012. Calendar dates with jiff

- **Status:** Accepted
- **Date:** 2026-12-31

## Context

Birth dates, contracts and the season calendar need days, weekdays and leap years. Windows, saves and packages must all agree on them. The game never needs the current time ([ADR 0005](0005-deterministic-simulation.md)).

## Decision

- `domain` uses `jiff::civil::Date` for every day in the game.
- We turn off its time zones. No other type of it is used.
- Packages and saves write a date as `2006-03-14`.

## Alternatives

- **chrono.** The usual choice, but its date arithmetic is easier to get wrong at the end of a month.
- **time.** It has no way to add months.
- **Our own type.** Calendar code looks simple and rarely is.

## Consequences

`domain` gets its first outside dependency.

## Enforcement

- The features are set once, in the workspace's `Cargo.toml`. Without them, jiff has no time zones.
- A lint bans `jiff::Timestamp::now`, which would read the clock.
