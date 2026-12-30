<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Patches

- **Prefix:** `PTCH`
- **Status:** Draft

## Summary

The game changes under the teams, as the real one does. A patch moves which champions and strategies are strong, so a draft that worked last split may not work in this one.

## Rules

- A big patch comes before each split, and a small one in the middle of it.
- The game writes the patches. It weakens champions that professional teams picked or banned too often, and strengthens the ones they ignored.
- A patch sometimes changes an objective or how much each side of the map helps.
- Patch notes on the news page list every change.
- AI teams and the user learn about a patch on the same day.

### Ownership

`moba` owns patches. An FPS would have its own, for weapons and maps.

## Moddable data

A package can script its patches with fixed dates and changes instead, for example to replay an older era.

## Screens

None yet. Mockups follow once the design sessions end.

## Scenarios

### PTCH-001: A dominant champion gets weaker

- **Given** a champion picked or banned in nearly every game of a split
- **When** the next big patch comes
- **Then** its OVR falls, and the patch notes say so

### PTCH-002: A scripted patch replaces the generated one

- **Given** a package with its own patch for a date
- **When** that date comes
- **Then** exactly the package's changes apply, and the game generates none

## Open questions

1. **How big is a patch?** Recommended: a big one changes up to 15 champions and a small one up to 6, by 1 to 4 OVR each.
