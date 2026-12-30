<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Talks

- **Prefix:** `TALK`
- **Status:** Draft

## Summary

How the user talks to players and what comes of it. Two Openfoot Manager bugs shaped this spec: the match never read morale, so the half-time talk did nothing, and a talk could be repeated to farm morale.

## Rules

### 1on1s

- The user picks a topic, then an approach: listen, encourage, be direct or demand more.
- The result depends on the player's personality, their trust in the user and their situation. No approach is always right.
- The user sees the reaction in words, not numbers.
- A talk must change something in matches, practice or contract talks. A test proves each effect.

### Limits

- The user can hold two 1on1s a day.
- Repeating a topic with the same player soon has no effect, and then annoys them.
- A talk or an answer takes effect once, even if the user presses the button twice.

### Players who come to the user

- A player can start a talk about playing time, a teammate, exhaustion, money or leaving.
- Ignoring them is an answer, and has its own effect.
- The user can settle a conflict between two players.

### Promises

- When the user promises something, the game tracks it with a deadline. The user can see every open promise.
- Breaking a promise costs trust.

### Ownership

`domain` owns talks and promises. They are the same in every genre.

## Moddable data

Packages define topics and the lines people say, in each language.

## Screens

None yet. Mockups follow once the design sessions end.

## Scenarios

### TALK-001: The day's limit

- **Given** the user has held two 1on1s today
- **When** they try to start a third
- **Then** the game refuses and says they can talk again tomorrow

### TALK-002: Pressing twice counts once

- **Given** a talk waiting for the user's approach
- **When** the user sends the same choice twice
- **Then** its effect applies once

### TALK-003: Morale reaches the match

- **Given** two identical teams with the same draft, one with higher morale
- **When** they play many games against each other
- **Then** the team with higher morale wins more of them

### TALK-004: A broken promise costs trust

- **Given** the user promised a player a starting place by a date
- **When** that date passes and the player hasn't started
- **Then** the player's trust in the user falls, and the promise is marked as broken

## Open questions

1. **Can the assistant hold a 1on1?** Recommended: yes, and then the player trusts the assistant more, not the user.
2. **Does a talk that the player starts count towards the two a day?** Recommended: no, so that the user never has to ignore someone because of the limit.
