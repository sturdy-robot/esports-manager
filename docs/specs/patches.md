<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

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
- A patch sometimes changes an objective or how much each side of the map helps.
- The patch notes on the meta page list every change. The news page tells that a patch came out and links to them.
- AI teams and the user learn about a patch on the same day.

### Meta page

- It shows the current patch, when it came out, and when the next one comes and how big it is.
- **Overview** has the most contested champions, the user's players with how the patch changed their best champion, how often each side of the map wins, and what the assistant makes of it.
- **Champions** lists every champion with its OVR, the change, how often it is picked or banned, how often it wins, and who on the user's team plays it.
- **Patch notes** lists what got stronger or weaker and why, for this patch and earlier ones.
- Numbers come from professional matches on that patch. They can cover all leagues or one. A champion with few games says so.
- Everyone sees the same numbers, AI teams included. A better assistant gives better advice about them.

### Ownership

`moba` owns patches. An FPS would have its own, for weapons and maps.

## Moddable data

A package can script its patches with fixed dates and changes instead, for example to replay an older era.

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

## Open questions

None.
