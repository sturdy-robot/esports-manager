<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Board

- **Prefix:** `BORD`
- **Status:** Accepted

## Summary

Who the user answers to. In Openfoot Manager, a board can sack a manager who meets every target. This one can't.

## Rules

- The board sets one goal for each split, such as "reach the playoffs", and one for the season. Goals fit how strong the team is compared with its league.
- The user always sees the goals and how the board feels about them, in words.
- A coach who meets their goals is never fired for results. The [finance spec](finance.md) says when money gets them fired.
- One missed split goal brings a warning. Two in a row, or a missed season goal, can get the coach fired. How far they missed by decides.
- The board can't fire a coach during their first split with the team.
- AI coaches follow the same rules.

### Ownership

`domain` owns the board. It is the same in every genre.

## Moddable data

Packages define the kinds of goal a board can set.

## Screens

None yet. Mockups follow once the design sessions end.

## Scenarios

### BORD-001: Meeting the goal is enough

- **Given** a coach whose goal is to reach the playoffs
- **When** the team loses its last five matches but reaches them
- **Then** the board doesn't fire the coach

### BORD-002: The first split is safe

- **Given** a coach in their first split with a team
- **When** the team loses every match
- **Then** the board doesn't fire them before the split ends

### BORD-004: One missed goal is a warning

- **Given** a coach in their second split with a team, who has met every goal so far
- **When** they miss the split goal
- **Then** the board warns them and doesn't fire them

### BORD-003: AI coaches get the same treatment

- **Given** a user and an AI coach with the same goal, results and time at their teams
- **When** the split ends
- **Then** the board decides the same for both

## Open questions

None.
