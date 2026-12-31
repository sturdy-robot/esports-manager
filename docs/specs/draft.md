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

- Each pick or ban has a time limit of 30 seconds. The [settings](settings.md) can make it 60 seconds or remove it.
- When the time runs out, the game locks in the champion the user has selected. With none selected, it takes the assistant's first suggestion.
- Selecting a champion doesn't lock it in. The user can change it until they press the button or the time runs out.
- During the other team's turn, the user can look at champions and select one for their own next turn.
- The user sees what the team has learned about the opponent, from matches, scrims and opponent review.
- The assistant suggests three picks at each turn, with a reason for each. Better knowledge of the opponent and a better assistant give better suggestions.
- After the picks, the user decides which player gets which champion.
- The user can delegate the draft at any turn. The assistant does what is left of it.
- Before the first game of a match, the user can go back to Home during the draft. The draft pauses with every pick, ban and the time left, and continues from there. It never starts again.
- AI teams draft with the same knowledge rules. They never see something the user couldn't see in their place, and that includes a champion the user has selected but not locked in.

### The other team's turn

- The other team takes 3 to 8 seconds for most picks and bans, and up to 20 when its best options are close to each other. It never runs out of time.
- While it decides, it shows the champions it is looking at. Its slot says that nothing is locked in.
- Some of those champions are a bluff. How often a team bluffs depends on its coach.
- The assistant says when they think it is a bluff. A better assistant is right more often.
- The waiting is only for show. The choice comes from the same seed, however long the wait is.

### What a draft is worth

- Between two equal teams, a great draft against an average one moves the chance to win from 50% to about 60%, before champion experience counts.
- Champions in a team have synergy with each other. It is part of that 10-point swing.

### Ownership

`moba` owns champions and the draft. `domain` knows only that a genre has a step before each game. An RTS would choose maps there, and an FPS would ban them.

## Moddable data

Packages define champions, classes, tier limits, patches and the draft rules of each competition. The game refuses a competition whose series could run out of champions, and says how many are missing.

## Screens

The [design language](../design/README.md#champions) has the pictures of the champions page and of one champion. In compact, they are under "More".

The draft has [its own pictures](../design/README.md#match-day): the user's pick, the other team's pick and the user's ban.

- The top bar says whose turn it is and whether they pick or ban, with an arrow towards that team and the time left. The user's turn fills their half with cyan.
- Picks and bans are at the bottom, one team on each side, with the button that locks in between them.
- The middle has the champions, how both teams compare so far, and the assistant's suggestions.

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

### DRFT-008: Time runs out with a champion selected

- **Given** the user's turn to pick, with a champion selected
- **When** the time runs out
- **Then** the user's team picks that champion

### DRFT-009: Time runs out with nothing selected

- **Given** the user's turn to ban, with no champion selected
- **When** the time runs out
- **Then** the user's team bans the assistant's first suggestion

### DRFT-010: No time limit

- **Given** the user turned off the time limit
- **When** ten minutes pass on their turn
- **Then** nothing is locked in, and the screen shows no countdown

### DRFT-011: Leaving doesn't restart the draft

- **Given** the first game's draft, with three picks made and 12 seconds left on the user's turn
- **When** the user goes back to Home and then opens the match again
- **Then** the same picks and bans are there, and the user has 12 seconds left

### DRFT-012: Looking isn't picking

- **Given** the other team shows a champion without locking it in
- **When** its turn ends with another champion
- **Then** only the second champion is picked, and the user can still pick the first

### DRFT-013: The wait doesn't change the draft

- **Given** the same teams, seed and user choices
- **When** the draft runs once with the waiting and once without it
- **Then** every pick and ban is the same

### DRFT-014: The other team doesn't read the user's mind

- **Given** two copies of the same draft, where the user selected a different champion in each before letting the other team choose
- **When** the other team picks
- **Then** it picks the same champion in both

## Open questions

None.
