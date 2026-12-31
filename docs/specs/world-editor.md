<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# World Editor

- **Prefix:** `EDIT`
- **Status:** Accepted

## Summary

Where people build and change worlds without writing files by hand. We also use it to write the base game. [ADR 0003](../adr/0003-packages.md) defines packages and says that the editor, the CLI and the game share one format and one set of checks.

## Rules

### Changing a world

- The user can press "edit" on any world, the base game included. Their changes go into their own package on top, and the original stays as it was.
- The editor shows each change against the original, and can undo any of them.

### What it edits

- Teams, players, staff, champions, leagues and patches have forms designed for them.
- Every other type, such as map rules and talk lines, has a simple form generated from the format. Nothing a package can hold is missing from the editor.
- The editor can fill a team, a league or a whole world with generated people. The user can lock what they like and generate the rest again.

### Testing

- The user can play one match or simulate a season inside the editor. It shows who won, which champions were picked and which teams went bankrupt. It uses the measuring tool from the [finance spec](finance.md).

### Mistakes

- The editor checks while the user types, and lists every problem with a link to its field.
- The user can save an unfinished world, but can't play or share it.
- Every change can be undone.

### Many entries at once

- A table with filters edits many entries together. It draws only the rows on screen.
- The table can be exported as CSV and imported again. An import shows what will change before it changes anything.

### Sharing

- A world is shared as one `.esm` file. Opening it shows the author, the licence and what it changes, and then asks before installing.
- The first version has no online browser.

### Ownership

`packages` owns loading, checking and saving. `app` owns the editor's use cases, which the CLI also calls. `src` only shows them.

## Moddable data

Everything a package can hold.

## Screens

None yet. Mockups follow once the design sessions end.

## Scenarios

### EDIT-001: The original stays untouched

- **Given** the base game
- **When** the user edits a player's nickname
- **Then** the change is in the user's own package, and the base game's files are the same as before

### EDIT-002: A world with problems can be saved but not shared

- **Given** a world with a player who has no team that exists
- **When** the user saves it and tries to share it
- **Then** it is saved, sharing is refused, and the problem links to that player's team field

### EDIT-003: Locked people stay

- **Given** a generated team with one locked player
- **When** the user generates the team again
- **Then** that player is unchanged, and the others are new

### EDIT-004: A large world stays usable

- **Given** a world with 20,000 players
- **When** the user scrolls to the last one
- **Then** the page never holds more than 200 rows

### EDIT-005: A CSV import can be refused

- **Given** a CSV file with an unknown role in one row
- **When** the user imports it
- **Then** nothing changes, and the message names the row, the column and the valid roles

### EDIT-006: The editor, the CLI and the game agree

- **Given** any package
- **When** each of the three checks it
- **Then** all three list the same problems

## Open questions

None.
