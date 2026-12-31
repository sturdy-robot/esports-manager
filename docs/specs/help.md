<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Help

- **Prefix:** `HELP`
- **Status:** Draft

## Summary

One page that explains the game's icons and numbers. Other screens stay short because the explanation is here.

## Rules

- The page explains champion mastery, morale, form, match performance, champion tiers, results, activities, champion classes and roles. It also explains OVR, potential, "together" and ranges.
- A fixed rule, such as how much a mastery tier boosts a champion, is written here. Other screens show the icon and the name, without the percentage.
- The page reads its names, limits and boosts from the installed world, so a world that changes them changes the page too.
- It is at the bottom of the sidebar. A card that shows an icon scale can have a help button that opens the page at that scale.
- Reading it never ends a turn or changes a career.

### Ownership

Each genre crate says which scales it has and what they mean. `src` only shows them.

## Moddable data

None of its own. It shows the tiers, limits, classes and roles that packages define.

## Screens

The [design language](../design/README.md#help) has the pictures. In compact, Help is under "More".

## Scenarios

### HELP-001: Every scale is explained

- **Given** a world with its own champion classes
- **When** the user opens Help
- **Then** each class is there with its icon and name

### HELP-002: The numbers match the rules

- **Given** a world where the highest mastery tier boosts a champion by 20%
- **When** the user opens Help
- **Then** that tier says 20%

### HELP-003: The help button opens the right part

- **Given** a player's champion pool
- **When** the user presses its help button
- **Then** Help opens at champion mastery

## Open questions

None.
