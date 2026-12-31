<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Help

- **Prefix:** `HELP`
- **Status:** Accepted

## Summary

The page that explains how the game works and what its icons and numbers mean. Other screens stay short because the explanation is here.

## Rules

- The page has five tabs:

  | Tab | What it explains |
  |---|---|
  | Basics | The user's job, days, the weekly plan, the season, the assistant, saving |
  | Players | Skills, growth, stamina and burnout, talks and trust, personality, teamwork, what each activity does |
  | Matches | Preparation, the draft, strategies, scrims, patches, champion mastery, what decides a game |
  | Club | The board, losing the job, money, fans, transfers, talent, the academy, staff |
  | Icons | Mastery, morale, form, performance, champion tiers, results, activities, classes and roles, and numbers such as OVR, potential, "together" and ranges |

- Each topic is a title, two or three short sentences, and a link to the screen it is about.
- The list starts small and grows with the game. A change that adds or alters a mechanic also updates its topic.
- Help explains rules. It never tells what the game hides, such as personality numbers or the chance to win.
- A fixed rule, such as how much a mastery tier boosts a champion, is written here. Other screens show the icon and the name, without the percentage.
- The page reads its names, limits and boosts from the installed world, so a world that changes them changes the page too.
- It is at the bottom of the sidebar. It opens at Basics. A card that shows an icon scale can have a help button that opens Icons at that scale.
- Reading it never ends a turn or changes a career.

### Ownership

The topics are a list in data, with their text in the locale files. Adding one needs no new screen. Each genre crate says which scales it has and what they mean. `src` only shows them.

## Moddable data

A package can add topics, and replace a topic that its rules make wrong. Help also shows the tiers, limits, classes and roles that packages define.

## Screens

The [design language](../design/README.md#help) has the pictures. In compact, Help is under "More".

## Scenarios

### HELP-001: Every scale is explained

- **Given** a world with its own champion classes
- **When** the user opens the Icons tab
- **Then** each class is there with its icon and name

### HELP-002: The numbers match the rules

- **Given** a world where the highest mastery tier boosts a champion by 20%
- **When** the user opens the Icons tab
- **Then** that tier says 20%

### HELP-003: The help button opens the right part

- **Given** a player's champion pool
- **When** the user presses its help button
- **Then** Help opens at champion mastery, in the Icons tab

### HELP-004: Every topic has its text

- **Given** the list of topics and a language of the game
- **When** the checks run
- **Then** each topic has a title and text in that language

### HELP-005: A package explains its own rules

- **Given** a package with different draft rules and its own draft topic
- **When** the user opens the Matches tab in that world
- **Then** the package's topic takes the place of the original

## Open questions

None.
