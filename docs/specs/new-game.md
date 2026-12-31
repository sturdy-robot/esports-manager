<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# New game and saving

- **Prefix:** `GAME`
- **Status:** Accepted

## Summary

How a career begins, and how the user keeps it. [ADR 0004](../adr/0004-sqlite-saves.md) defines the save file, and [ADR 0009](../adr/0009-portable-data-folder.md) says where it lives.

## Rules

### Starting

1. The user picks a world.
2. They create their coach.
3. They choose a team, or start unemployed.
4. They choose when to start:
   - **Start with the season** begins in early January, with the roster as it is. This is the default.
   - **Build the roster** begins in mid-November, when the transfer window opens.

### Saving

- The game saves by itself every day, and keeps the last three of those saves.
- The user can save by hand at any time outside a match.

### Ownership

`app` owns starting and saving.

## Moddable data

A world is one or more packages.

## Screens

None yet. Mockups follow once the design sessions end.

## Scenarios

### GAME-001: Starting unemployed

- **Given** a new coach
- **When** the user chooses to start without a team
- **Then** the world starts, and they can receive job offers

### GAME-004: Starting early opens the window

- **Given** a new game that starts with "build the roster"
- **When** the first day begins
- **Then** the transfer window is open, and the season's first match is in January

### GAME-002: Only three automatic saves remain

- **Given** a game with three automatic saves
- **When** another day passes
- **Then** the oldest one is replaced, and saves made by hand are untouched

### GAME-003: No saving during a match

- **Given** a match has started
- **When** the user tries to save
- **Then** the game says that they can save after the match

## Open questions

None.
