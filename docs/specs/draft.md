<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Champions and draft

- **Prefix:** `DRFT`
- **Status:** Accepted

## Summary

What a champion is, and how two teams choose them. The draft is the last thing the user controls before a game, so it has to reward preparation.

## Rules

### Champions

- A champion has an OVR, the roles it suits, a class such as tank or assassin, and a strength for the early, mid and late game.
- The class sets the champion's other strengths, such as engage or poke. A package can change them for a single champion.
- Patches tune the game between splits and shift which champions are strong. A patch can change champion OVRs and how much each side of the map helps, which the [match spec](match.md) uses.
- The base package has about 100 invented champions. Some refer to real ones in a satirical way.

### Format

- The default rules are those of 2026:
  - **Fearless Draft:** a champion picked in one game of a series can't be picked again by either team in that series.
  - **First Selection:** one team chooses either its side or its draft position. The other team gets the choice that remains.
  - Each team has five bans and five picks.
- Each competition can change these rules.

### Drafting

- The draft has no timer.
- The user sees what the team has learned about the opponent, from matches, scrims and opponent review.
- The assistant suggests three picks at each turn, with a reason for each. Better knowledge of the opponent and a better assistant give better suggestions.
- After the picks, the user decides which player gets which champion.
- The user can delegate the draft.
- AI teams draft with the same knowledge rules. They never see something the user couldn't see in their place.

### What a draft is worth

- Between two equal teams, a great draft against an average one moves the chance to win from 50% to about 60%, before champion experience counts.
- Champions in a team have synergy with each other. It is part of that 10-point swing.

### Ownership

`moba` owns champions and the draft. `domain` knows only that a genre has a step before each game. An RTS would choose maps there, and an FPS would ban them.

## Moddable data

Packages define champions, classes, patches and the draft rules of each competition. The game refuses a competition whose series could run out of champions, and says how many are missing.

## Screens

None yet. Mockups follow once the design sessions end.

## Scenarios

### DRFT-001: Fearless locks a picked champion

- **Given** a champion that either team picked in the first game of a series
- **When** the second game's draft starts
- **Then** neither team can pick it

### DRFT-002: A new series starts fresh

- **Given** a series that has ended
- **When** the same teams start another series
- **Then** every champion is available

### DRFT-003: First Selection splits the choices

- **Given** the team with First Selection chooses its side
- **When** the other team chooses
- **Then** it chooses whether to draft first or second

### DRFT-004: A competition needs enough champions

- **Given** a package with 59 champions and a Fearless best-of-five competition
- **When** the game loads it
- **Then** it refuses the package, and says that the competition needs at least 60 champions

### DRFT-005: A great draft gives an edge, not the game

- **Given** two equal teams, one with a great draft and one with an average draft
- **When** they play 10,000 games
- **Then** the team with the great draft wins between 57% and 63% of them

## Open questions

None.
