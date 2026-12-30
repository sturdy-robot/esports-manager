<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Talent and academy

- **Prefix:** `TLNT`
- **Status:** Draft

## Summary

How the user finds players nobody knows yet, and where young players grow.

## Rules

### The ladder

- Each region has a solo queue ladder that changes every day. Professional players are on it too.
- The user sees a nickname, a rank, a win rate and the most-played champions.
- Skills and personality stay hidden until the user sends a scout or invites the player.
- AI teams see the same ladder and compete for the same people.

### Tryouts

- The user can invite someone without a team to a tryout, which is a few days of scrims with the team.
- A tryout shows their skills, their personality and how they fit with the others. It uses the team's scrim slots.

### Academy

- A team can have up to five academy players, who play in an academy league.
- The user can move a player between the academy and the main team at any time.
- The academy league starts as a placeholder with simple results.

### Ownership

`domain` owns the ladder, scouting, tryouts and academies. A genre crate says what a ladder entry shows, such as champions in a MOBA.

## Moddable data

Packages define each region's ladder size and where its new players come from.

## Screens

None yet. Mockups follow once the design sessions end.

## Scenarios

### TLNT-001: The ladder hides what nobody knows

- **Given** a ladder player nobody has scouted
- **When** the user opens their profile
- **Then** it shows nickname, rank, win rate and champions, and says that skills and personality are unknown

### TLNT-002: A tryout uses scrim slots

- **Given** a team with scrims planned on a tryout's days
- **When** the tryout takes place
- **Then** the invited player takes part in those scrims, and the user learns their skills

### TLNT-003: The academy is full at five

- **Given** an academy with five players
- **When** the user tries to add a sixth
- **Then** the game refuses, and says that one must leave first

## Open questions

1. **How long is a tryout?** Recommended: three days, for one invited player at a time.
