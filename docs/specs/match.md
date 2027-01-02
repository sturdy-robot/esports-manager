<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# MOBA match

- **Prefix:** `MTCH`
- **Status:** Accepted

## Summary

How a MOBA game plays out once the draft is over. Every result has a cause that the commentary can explain. The [research](../research/match-simulation.md) has the real data and the lessons from the Python engine.

## Rules

### Match day

- On the day of a match, **Continue** becomes **Play match** and opens the match.
- Before the first game, the user chooses the strategy and the five who play, sees what the team knows about the opponent, and can leave the whole match to the assistant.
- Until the user chooses who plays, the best player in each role starts, by OVR. If two have the same OVR, the game always picks the same one. A role that nobody in the team plays stays empty.
- The user can go back to Home until the first game starts. From then on they stay in the match until it ends.
- After each game, the screen gives the main reasons for the result. They come from what happened in the game.
- Between games, the user can talk to the team, change the plan or the lineup, and then drafts again. The [talks spec](talks.md) has the team talks.
- After the last game, the user sees how each player did, how morale changed, what the match changed for the team, and has the final team talk.

### Engine

- The engine moves in steps of a few seconds. Players have a place on the map, gold and experience, and choose what to do at each step.
- Fights and objectives come from those choices. The engine never picks an event at random and then looks for someone to do it.
- When two sides contest something, the result depends on the difference between their values, not on each side's share of the total.
- A player's value starts from their combined OVR and adds the individual skills that matter for that moment, as the [players spec](players.md) says. Stamina, morale and form change it.
- One engine plays every game in every league, scrims included.
- The same seed gives the same game.

### Who wins

- When one team leads by the same combined OVR in every role, it wins a single game this often. Both sides of the map are averaged:

  | Lead | Wins |
  |---|---|
  | 0 | 50% |
  | 5 | 65% |
  | 10 | 80% |
  | 20 | 95% |

- Until the engine is there, this table alone decides each game, with the average OVR of each team's starters after their [morale](players.md#condition) counts. That average isn't rounded, so one player's morale counts too. Between two lines, the chance grows evenly. Over a lead of 20 it stays at 95%.

### What a game leaves behind

**Every game keeps a record of what happened in it.** The result screen, the players' marks, their form, the news and the fans' posts all read the same record, so they never disagree. Nothing outside a game adds to it.

| In the record | For |
|---|---|
| Length in minutes | The game |
| The biggest gold lead of each team, and the minute | The game |
| Towers and objectives taken, once the engine is there | Each team |
| Kills, deaths and assists | Each player |
| The biggest multi kill | Each player |
| The mark | Each player |
| The turning point: the minute, what was decided, such as a Baron attempt, and how much gold it cost | A game that the leading team lost |

- The mark for a match is the average of its games. The **best player** of a match is the one of the winning team with the best marks. The **worst** is the one of the losing team with the worst. If two are equal, the kills, deaths and assists decide.
- The record keeps the games of a series in order.
- **A turning point has a cause.** It is more likely in a team with weak shotcalling. Players with low mentality get worse in matches that decide a lot, and those with low tilt resistance get worse after a game that went wrong.
- The numbers add up: the kills of one team are the deaths of the other.
- Until the engine is there, the game makes the record from the result, the strength of each player, their form and their morale. A stronger player has a good game more often, and anyone can have a bad day. The engine replaces this, and the record stays the same. **Until then, a bad call or tilt says how a game was lost, and doesn't change who wins.**

### How long games last

- A game between equal teams lasts about 33 minutes on average.
- The bigger the gap between the teams, the shorter the game: about 29 minutes on average with a 10-point lead, and 25 with a 20-point lead. The most one-sided games end in 20 to 25 minutes.
- A strong team takes objectives sooner and ends the game with its lead.
- This comes from the engine itself. It has no rule that ends a one-sided game early.

### Sides

- One side of the map can have an advantage. The current patch sets how big it is and which side has it.
- The base package's first patch gives blue side about 52% between equal teams.

### Strategy

- The team's strategy guides what players choose to do, such as where the jungler goes.
- A strategy the team hasn't practised leads to late or wrong choices.
- A strategy works best with champions that suit it.

### Watching

- Two casters comment. One describes the action, and the other explains why it happened.
- The user chooses to read every moment or only the highlights, sets the speed, and can skip to the result.
- A 2D map comes later, and reads the same data as the commentary. Its mockups decide whether it goes in the centre or in its own tab.
- The user can't act during a game.

### Ownership

`moba` owns the engine. `domain` owns the series, the lineups and the result.

## Moddable data

Packages define the [map's rules](packages.md#map): objectives, their timers, waves and what each one gives. [Patches](patches.md#patches-from-a-package) change them during a career. A package can therefore play an older era of the genre. Commentary lines are package data too, in each language.

## Screens

The [design language](../design/README.md#match-day) has the pictures. Every screen of a match fills the window, without the sidebar or the bottom bar.

## Scenarios

### MTCH-001: The better team wins as often as it should

- **Given** two teams where one leads by 10 combined OVR in every role
- **When** they play 10,000 games, half on each side
- **Then** the better team wins between 77% and 83% of them

### MTCH-002: One-sided games end sooner

- **Given** a pair of equal teams, and a pair where one leads by 20 combined OVR in every role
- **When** each pair plays 10,000 games
- **Then** the first pair's games average 32 to 34 minutes, and the second pair's average 24 to 26

### MTCH-003: The same seed gives the same game

- **Given** the same two teams, drafts and seed
- **When** the game is played twice
- **Then** every moment and the result are the same

### MTCH-004: Every kill has a cause

- **Given** any kill in a game
- **When** the user reads its commentary
- **Then** the players named were in the same place at that moment

### MTCH-005: A package can remove an objective

- **Given** a package whose map has no Baron
- **When** a game is played
- **Then** the game ends normally, and nobody takes a Baron

### MTCH-006: A patch moves the side advantage

- **Given** two equal teams, and a patch that gives blue side a bigger advantage than the patch before it
- **When** they play 10,000 games on each patch
- **Then** blue side wins more often on the new patch

### MTCH-007: Continue becomes Play match

- **Given** a day with a match for the user's team
- **When** the user is on Home
- **Then** the main button says "Play match" and opens the match

### MTCH-008: No way back once a game has started

- **Given** a match whose first game has started
- **When** the user looks for a way back to Home, in the game or between games
- **Then** there is none until the match ends

### MTCH-009: The best player in each role starts

- **Given** a team with two players in one role, and a user who hasn't chosen who plays
- **When** the user opens the squad
- **Then** the one with the higher OVR is a starter, and the other is a substitute

### MTCH-010: An equal or missing player

- **Given** a team with two mid players of the same OVR, and no top player
- **When** the user opens the squad twice
- **Then** the same mid player starts both times, and nobody starts as top

### MTCH-011: Everything agrees about a game

- **Given** a match in which the winner's mid player has the most kills and the best mark
- **When** the user reads the result, the player's page and the article about the match
- **Then** all three have the same kills, deaths and assists

### MTCH-012: The numbers add up

- **Given** any game
- **When** its record is made
- **Then** the kills of each team are as many as the deaths of the other, and no player has more kills in one multi kill than in the whole game

### MTCH-013: The best and the worst player

- **Given** two players of the winning team with equal marks for the match
- **When** the game names the best player
- **Then** it is the one with the most kills and assists left after taking away the deaths

### MTCH-014: A bad call has a cause

- **Given** a team that lost a game in which it was ahead
- **When** the record of the game is made
- **Then** it can have a bad call soon after the team's biggest lead, and the worse the team's best caller is, the more often it has one

## Open questions

None.
