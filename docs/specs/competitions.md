<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Competitions and calendar

- **Prefix:** `COMP`
- **Status:** Accepted

## Summary

The leagues, the international events and the year they fit into. The [research](../research/season-2026.md) describes the real 2026 season we start from.

## Rules

### Leagues

- The base package has five leagues with the team counts, dates and playoff style of the real ones: 14 teams in the one based on the LPL, 10 each for the LCK and LEC, and 8 each for the LCS and CBLOL.
- Unusual parts of the real formats, such as guest teams, are left out at first.

### Building blocks

- A competition is a list of stages: round robin, groups, Swiss, play-ins, and single or double elimination.
- Each stage sets its series length, its draft rules and who moves on.

- Ties in the standings are broken by the results between the tied teams, then by game difference, then by one deciding game.

### International events

| Based on | First Stand | MSI | Worlds |
|---|---|---|---|
| LCK | 2 | 2 | 4 |
| LPL | 2 | 2 | 4 |
| LEC | 2 | 2 | 3 |
| LCS | 1 | 1 | 3 |
| CBLOL | 1 | 1 | 2 |
| **Teams** | **8** | **8** | **16** |

- Worlds starts with a Swiss stage. It has no play-in.

### The break in December

- Players are on break. There are no matches, and almost no team accepts a scrim. Transfers and tryouts continue.

### When the user's team is out

- Rest, practice, scrims and tryouts continue. The user can follow the events they missed.

### Ownership

`domain` owns stages, standings and the calendar. A 1v1 RTS league uses the same blocks.

## Moddable data

Packages define leagues, stages, dates, places and prizes. The game refuses a competition where the numbers don't fit, such as a 16-team stage that receives 15 teams, and names the stage.

## Screens

None yet. Mockups follow once the design sessions end.

## Scenarios

### COMP-001: Places fill from the league results

- **Given** a finished third split
- **When** Worlds is set up
- **Then** it has 16 teams, with each league's number of places from the table

### COMP-002: Numbers that don't fit are refused

- **Given** a package whose 16-team Swiss stage receives 15 teams
- **When** the game loads it
- **Then** it refuses the package, and names the stage and both numbers

### COMP-004: Head to head comes first

- **Given** two teams with the same record, where one beat the other and has a worse game difference
- **When** the standings are made
- **Then** the team that won their match is ahead

### COMP-003: Life goes on after an early exit

- **Given** a team with no matches left in a split
- **When** the user continues
- **Then** its weekly plan still runs, and time doesn't stop for other teams' matches

## Open questions

None.
