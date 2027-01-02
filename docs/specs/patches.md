<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Patches

- **Prefix:** `PTCH`
- **Status:** Accepted

## Summary

The game changes under the teams, as the real one does. A patch moves which champions and strategies are strong, so a draft that worked last split may not work in this one.

## Rules

- A big patch comes before each split, and a small one in the middle of it.
- The game writes the patches. It weakens champions that professional teams picked or banned too often, and strengthens the ones they ignored.
- A big patch changes up to 15 champions, and a small one up to 6. Each changes by 1 to 4 OVR.
- A patch sometimes changes an objective or how much each side of the map helps. The game's own patches only change numbers. They never add or remove an objective.
- The patch notes on the meta page list every change. The news page tells that a patch came out and links to them.
- AI teams and the user learn about a patch on the same day.

### Meta page

- It shows the current patch, when it came out, and when the next one comes and how big it is.
- **Overview** has the most contested champions, the user's players with how the patch changed their best champion, how often each side of the map wins, and what the assistant makes of it.
- **Patch notes** lists what got stronger or weaker and why, for this patch and earlier ones.
- Numbers come from professional matches on that patch. They can cover all leagues or one. A champion with few games says so.
- The full list is on the [champions page](draft.md#champions-page).
- Everyone sees the same numbers, AI teams included. A better assistant gives better advice about them.

### Patches from a package

- **The map of a match is the base map with every patch up to that day.** It can therefore change several times in one year.
- A package's patch can add, change or remove an objective, and change the sides and the champions.
- After a package's last patch, its map stays, and the game writes the next patches.
- When two packages both write patches, all of them apply, in the order of their dates. A patch with the same id as one from an earlier package replaces it, as everywhere else.

### Ownership

`moba` owns patches. An FPS would have its own, for weapons and maps.

## Moddable data

A package can script its patches with fixed dates and changes instead, for example to replay an older era. The [package spec](packages.md#patches) has an example.

## Screens

The [design language](../design/README.md#meta) has the pictures. In compact, Meta is under "More".

## Scenarios

### PTCH-001: A dominant champion gets weaker

- **Given** a champion picked or banned in nearly every game of a split
- **When** the next big patch comes
- **Then** its OVR falls, and the patch notes say so

### PTCH-002: A scripted patch replaces the generated one

- **Given** a package with its own patch for a date
- **When** that date comes
- **Then** exactly the package's changes apply, and the game generates none

### PTCH-003: The meta page counts only this patch

- **Given** a champion picked in every game before a patch, and in none since
- **When** the user opens the meta page
- **Then** the champion's share is 0%, and its share before the patch is in the earlier one's numbers

### PTCH-004: An objective arrives in the middle of a year

- **Given** a package with a patch that adds an objective on 5 May
- **When** the same teams play on 4 May and on 5 May
- **Then** only the second match has the objective

### PTCH-005: The game goes on after the last scripted patch

- **Given** a package whose last patch removed an objective
- **When** the date of the next big patch comes
- **Then** the game writes that patch, and the objective doesn't come back

### PTCH-006: Two packages with patches

- **Given** a package with a patch on 5 May, and a later package with one patch on 2 June and another with the same id as the first
- **When** both dates have passed
- **Then** the later package's two patches applied, and the first package's didn't

## Open questions

None.
