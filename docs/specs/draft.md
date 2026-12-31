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

### Champions page

- It lists every champion, as a table or grouped by tier. Both use the same filters: role, class, strongest part of the game, tier, and who on the user's team plays it.
- The table has each champion's tier, role, class, strongest part of the game, OVR, change in the current patch, and how often it is picked or banned and wins. It is about the champion, so it has no players.
- A champion's **tier** says how strong it is on the current patch. It comes from its OVR alone:

  | Tier | OVR |
  |---|---|
  | S | 88 or more |
  | A | 84 to 87 |
  | B | 80 to 83 |
  | C | 75 to 79 |
  | D | 74 or less |

- This tier belongs to the champion. The tiers in the [players spec](players.md) say how well a player knows it.

### One champion

Each champion has a page. Every mention of a champion leads to it.

- The top has its picture, roles, class, tier, OVR, change in the current patch, what it is good at, how often it is picked or banned and wins, and similar champions.
- **Overview** has the user's players with their mastery, who plays it most in other teams, its strength early, mid and late, and its matchups.
- **Players** lists everyone known to play it:
  - The user's players, the academy included, with their mastery, their progress to the next tier and the combined OVR.
  - Players of other teams, with their games and wins on this patch. Their mastery is exact, a range or "not scouted", depending on what the user has learned.
  - Solo queue players, with their place on the ladder.
- **History** has its OVR, tier and use on each patch, with the reason for each change, and the games in which the user's team played it.
- **Matchups** say which champions it is good with and which it struggles against, with the reason. They come from the classes and strengths above.
- The user can start practice with the champion from here.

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

Packages define champions, classes, tier limits, patches and the draft rules of each competition. The game refuses a competition whose series could run out of champions, and says how many are missing.

## Screens

The [design language](../design/README.md#champions) has the pictures of the champions page and of one champion. In compact, they are under "More". The draft's own mockups come later.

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

### DRFT-006: A patch moves a champion's tier

- **Given** a champion with 87 OVR, in tier A
- **When** a patch raises it to 88
- **Then** the champions page shows it in tier S

### DRFT-007: Other teams' mastery is only what the user knows

- **Given** a player of another team who the user never scouted
- **When** the user opens the page of a champion that player uses
- **Then** the page shows their games and wins, and says "not scouted" for their mastery

## Open questions

None.
