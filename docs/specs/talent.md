<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Talent and academy

- **Prefix:** `TLNT`
- **Status:** Accepted

## Summary

How the user finds players nobody knows yet, and where young players grow.

## Rules

### The ladder

- Each region has a solo queue ladder that changes every day. Professional players are on it too.
- The user sees a nickname, a rank, a win rate and the most-played champions.
- Skills and personality stay hidden until the user sends a scout or invites the player.
- AI teams see the same ladder and compete for the same people.

### Tryouts

- The user can invite someone without a team to a tryout, which is three days of scrims with the team. A team can hold one tryout at a time.
- A tryout shows their skills, their personality and how they fit with the others. It uses the team's scrim slots.

### Academy

- A team can have up to five academy players, who play as a team of their own.
- The user can move a player between the academy and the main team at any time.
- The academy plays in a second-tier league, which starts as a placeholder with simple results. The [competitions spec](competitions.md#leagues) has the levels.
- **The staff run the academy,** and the user can take over and hand it back.
- Its logo is the main team's with a small "A" in a corner, unless its package gives it its own.
- **A sister team has the main team's logo on a square of its own colour,** unless its package gives it its own logo. It has no letter, because a W or an L would look like a result.
- The name of an academy or a sister team is always beside its logo, so nobody has to know the letter or the colour.

None of this is built yet.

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

- **Academies and sister teams** need their own design session before anyone builds them. Older seasons had more of them, and some early Korean teams had a sister team in the same league. Open points:
  - whether an academy or sister team is a normal team that belongs to an organisation
  - how a player moves between the teams, and what it means for their contract and morale
  - what happens when an academy wins promotion to its main team's league
  - who runs a sister team
  - how the user switches between two teams on the Squad page
