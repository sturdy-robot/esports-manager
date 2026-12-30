<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Transfers

- **Prefix:** `TRAN`
- **Status:** Draft

## Summary

How players and staff move between teams. The [finance spec](finance.md) defines contracts, budgets and when the windows open.

## Rules

### Agreeing a move

1. **With the team:** the buyer agrees a fee, or pays the release fee, which the team can't refuse. A free agent skips this step.
2. **With the player:** they negotiate salary, length, bonuses and promised role over a few rounds.

- The player weighs salary, promised role, how strong the team is, and who they know there. Personality changes what matters most to them.
- Several teams can bid for the same player at once.
- A move happens completely or not at all. If either side can't meet the terms on the day, no money or player moves.

### Foreign players

- Each league sets how many foreign starters a team can use. The default is two.

### AI teams

- AI teams sign and sell players, hire and fire coaches, scout the ladder and approach the user's people, by the same rules as the user.
- The user's job offers come from AI teams that need a coach.

### Ownership

`domain` owns transfers. They are the same in every genre.

## Moddable data

Packages define each league's limit on foreign players.

## Screens

None yet. Mockups follow once the design sessions end.

## Scenarios

### TRAN-001: A release fee can't be refused

- **Given** a player whose contract has a release fee
- **When** a team pays it in an open window
- **Then** that team can negotiate with the player, whatever their current team wants

### TRAN-002: A failed move changes nothing

- **Given** an agreed transfer
- **When** the buyer can no longer pay on the day it completes
- **Then** the player stays, no ledger changes, and both teams are told why

### TRAN-003: Too many foreign starters

- **Given** a league with a limit of two foreign starters
- **When** the user picks a lineup with three
- **Then** the game refuses the lineup, and names the players who count

## Open questions

1. **How many rounds of negotiation?** Recommended: up to three. After that the player walks away and won't talk again for a month.
2. **When is a player no longer foreign?** Recommended: after four years in the region. The league's package can change it.
