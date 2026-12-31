<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Packages

- **Prefix:** `PKGE`
- **Status:** Draft

## Summary

How the files of a world are laid out, and what the game says when one of them is wrong. [ADR 0003](../adr/0003-packages.md) says why packages exist and why they are written in RON. The [World Editor](world-editor.md) writes the same files.

## Rules

### Files

- A package is a folder:

  ```text
  my_world/
    manifest.ron
    teams/jacare.ron
    players/pavio.ron
    roles/mid.ron
  ```

- **One file holds one thing, and the file's name is its id.** `players/pavio.ron` is `player:pavio`. The id isn't repeated inside the file, so the two can't disagree.
- A file name has only lowercase letters without accents, digits and `_`, so it works on every system. Names that Windows refuses, such as `con`, are a problem on every system.
- One thing points at another with its kind and id, such as `team: "team:jacare"`.
- A file or folder that the game doesn't know is a problem. If it were ignored, a folder called `player` instead of `players` would lose every player without a word. `README.md`, files that start with `LICENSE`, and names that start with a dot are allowed.

### Manifest

- It has the package's id, title, version, authors, licence and genre, the version of the format, and the ids of the packages it needs.
- The format is version 1. The game refuses a version it doesn't know, and doesn't report the files inside that package.
- A package comes after every package it needs. The game refuses the world if one is missing or comes later.

### Several packages

- A world is one or more packages, in order.
- A thing with a new id is added. A thing with the id of an earlier one replaces all of it.

### Problems

- The game checks every file and lists all the files with problems, not only the first.
- A problem has the file, the line and column, the field, and what to write instead, in the user's language.
- RON stops at the first mistake in a file, so a file can show one mistake at a time. Things that point at nothing are all listed.
- A world with a problem can't be played.

### Ownership

`packages` reads the files and finds the problems. `domain` and `moba` decide which values are valid. `app` has the use case that the CLI and the World Editor call.

## Moddable data

This version reads teams, players and roles. Champions, mastery tiers, translations and pictures come next, each with the screen that uses it.

- **Team:** name, and a tag of two to four capital letters or digits.
- **Player:** nickname, birth date (`"2006-03-14"`), country (`"BR"`), languages with a level (`"pt": Native`), team, role and skills. The levels are VeryBasic, Basic, Good, Fluent and Native. A player with no team is a free agent. The game generates the personality, so a package can't set it.
- **Role:** its place in the line-up, and the weight of each skill in the OVR. A skill without a weight doesn't count.

## Screens

None. The CLI has `esm validate <folder>...`, which takes the packages in order.

## Scenarios

### PKGE-001: A good world

- **Given** a package with a role, a team and a player
- **When** the user validates it
- **Then** the game shows its title, version and authors, and how many teams and players the world has

### PKGE-002: A value outside its limits

- **Given** a player whose laning is 120
- **When** the user validates the package
- **Then** the problem has the file, line and column, names `skills.laning`, and says that a skill goes from 1 to 99

### PKGE-003: A misspelled field

- **Given** a player with a field called `nicknam`
- **When** the user validates the package
- **Then** the problem names it and lists the fields a player has

### PKGE-004: Something that points at nothing

- **Given** a mod with a player in `team:nobody`, and no team with that id in any package
- **When** the user validates the world
- **Then** the problem is on that line of the mod's file

### PKGE-005: Every broken file is listed

- **Given** two files with a mistake each
- **When** the user validates the package
- **Then** both are listed

### PKGE-006: A later package replaces

- **Given** a base package with `team:jacare`, and a mod after it with its own `teams/jacare.ron`
- **When** the game loads both
- **Then** the world has one `team:jacare`, and it is the mod's

### PKGE-007: A file in the wrong place

- **Given** a package with a folder called `player`
- **When** the user validates it
- **Then** the game says that it doesn't know that folder

### PKGE-008: A package without what it needs

- **Given** a mod that needs `base`
- **When** the user validates it alone, or puts it before `base`
- **Then** the problem names `base`

### PKGE-009: The same key twice

- **Given** a player whose languages list `pt` twice
- **When** the user validates the package
- **Then** the problem is on the line of the second one

### PKGE-010: A package made for a newer game

- **Given** a package in format 2, and a mod that needs it
- **When** the user validates both
- **Then** the only problem is that this game can't read format 2

## Open questions

1. **Should a mod be able to change one field and keep the rest?** Recommended: not yet. A whole file is easier to understand, and the World Editor can write it for people. Its cost is that a mod keeps an old copy when the base game later changes the same player.
