<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# MOBA match

- **Prefix:** `MTCH`
- **Status:** Draft

## Summary

How a MOBA game plays out once the draft is over. Every result has a cause that the commentary can explain. The [research](../research/match-simulation.md) has the real data and the lessons from the Python engine.

## Rules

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

### How long games last

- A game between equal teams lasts about 33 minutes on average.
- The bigger the gap between the teams, the shorter the game. A strong team takes objectives sooner and ends the game with its lead.
- This comes from the engine itself. It has no rule that ends a one-sided game early.

### Strategy

- The team's strategy guides what players choose to do, such as where the jungler goes.
- A strategy the team hasn't practised leads to late or wrong choices.
- A strategy works best with champions that suit it.

### Watching

- Two casters comment. One describes the action, and the other explains why it happened.
- The user chooses to read every moment or only the highlights, sets the speed, and can skip to the result.
- A 2D map comes later, and reads the same data as the commentary.
- The user can't act during a game.

### Ownership

`moba` owns the engine. `domain` owns the series, the lineups and the result.

## Moddable data

Packages define the map's rules: objectives, their timers, waves and what each one gives. A package can therefore play an older era of the genre. Commentary lines are package data too, in each language.

## Screens

None yet. Mockups follow once the design sessions end.

## Scenarios

### MTCH-001: The better team wins as often as it should

- **Given** two teams where one leads by 10 combined OVR in every role
- **When** they play 10,000 games, half on each side
- **Then** the better team wins between 77% and 83% of them

### MTCH-002: One-sided games end sooner

- **Given** a pair of equal teams, and a pair where one leads by 20 combined OVR in every role
- **When** each pair plays 10,000 games
- **Then** the second pair's games are shorter on average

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

## Open questions

1. **How long should a one-sided game last?** Recommended: about 29 minutes with a 10-point lead and 25 minutes with a 20-point lead, tuned with the measuring tool.
2. **Is one side of the map better?** At Worlds 2026, blue side won 57%. Recommended: a small edge, about 52%, so that First Selection is a real choice. Packages can change it.
