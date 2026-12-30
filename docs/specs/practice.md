<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Practice and scrims

- **Prefix:** `PRAC`
- **Status:** Draft

## Summary

How the user spends the team's time between matches. Every slot given to one thing is taken from another, and tired players stop improving.

## Rules

### Weekly plan

- The user makes one plan for the whole team, and can set exceptions for single players.
- The plan repeats every week until the user changes it.
- The user can delegate filling it in.

### Activities

| Activity | Stamina | What it gives |
|---|---|---|
| Scrim | Costs the most | Champion experience, synergy, knowledge of the opponent |
| Strategy practice | Costs some | Experience with one strategy |
| Opponent review | Costs a little | Knowledge of the next opponent |
| Assigned champion practice | Costs less than a scrim | Experience with one champion |
| Free solo queue | Restores a little | Morale, a little practice |
| Streaming | Costs a little | Income and fans |
| Rest | Restores the most | Recovery from burnout |

- The amounts are package data. We tune them so that two scrims and one assigned solo queue session a day, with one rest day a week, is just sustainable. More than that builds burnout.

### Scrims

- The user asks another team for a block of up to three games. That team accepts or refuses based on the user's reputation and how useful past scrims were.
- The user can draft a scrim or delegate it.
- Both teams learn what the other picks. The user can hide their best champions, and then gains less from the scrim.

### Strategies

- A strategy is a plan that the team learns over time, such as "win early lanes", "play for objectives" or "protect the carry".
- The more the team practises it, the better they execute it in a match.
- A team that knows several strategies well is harder to prepare for.

### Skill growth

- Skills grow slowly, through practice and matches. Each player focuses on one skill at a time.
- Youth, work ethic and good coaches speed growth up. It slows as a player gets near their potential.

### Ownership

`domain` owns plans, activities, scrim requests and growth. A genre crate owns its strategies and what a scrim teaches. A 1v1 RTS uses the same plan with one player.

## Moddable data

Packages define activities with their effects, and strategies.

## Screens

None yet. Mockups follow once the design sessions end.

## Scenarios

### PRAC-001: The weekly plan repeats

- **Given** a weekly plan with a scrim on Monday afternoon
- **When** a week passes and the user changes nothing
- **Then** the next Monday afternoon has a scrim too

### PRAC-002: An exception applies to one player

- **Given** a team plan with a scrim on Monday afternoon, and an exception that gives one player rest
- **When** Monday afternoon comes
- **Then** that player rests, a substitute takes their place, and the others play the scrim

### PRAC-003: The target week is just sustainable

- **Given** a player with full stamina and a week of two scrims and one assigned solo queue session a day, with one rest day
- **When** they repeat it for a whole split
- **Then** they don't burn out, and with one more scrim instead of the rest day, they do

### PRAC-004: A scrim shows both teams' picks

- **Given** two teams that know nothing about each other's champions
- **When** they play a scrim
- **Then** each team knows which champions the other picked

## Open questions

1. **What happens when an exception leaves too few players for a scrim?** Recommended: warn the user when they set it, and cancel the scrim if they don't fix it. Cancelling makes that team less willing next time.
