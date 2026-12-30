<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Core loop

- **Prefix:** `LOOP`
- **Status:** Draft

## Summary

What the user does from one day to the next, and what the game is trying to be good at. Every other spec builds on this one.

The game is about people first and the draft second. When two systems compete for time or attention, that order decides.

## Rules

### Role

- The user is both head coach and general manager of one team.
- The user can delegate any job to their assistant, including taking part in matches. How long a season takes to play therefore depends on how much the user delegates, so the game has no target length.
- The board sets goals and judges the user on them.

### Time

- One turn is one day. A day has three slots: morning, afternoon and night.
- Scrims, solo queue, streaming and rest compete for those slots.
- **Continue** moves time forward to the next thing that needs the user.

### Matches

- The user's work happens before the match: studying the opponent, preparing a strategy and drafting.
- Once a game starts, its result depends on how both teams execute. The user is meant to feel helpless at times.

### Career

- The board can fire the user. The world carries on, and other teams can offer the user a job.

### First playable version

- One genre, MOBA, played over whole seasons in several regions.
- It has New Game, Load Game, Settings, schedules, scrims, practice, talking to players, talent discovery in solo queue, and transfers.
- A feature can start as a placeholder while we work on another one. None is postponed to a later version.
- The World Editor gets its own design session.

### Ownership

`domain` owns days, slots, the board and the career, because they are the same for a 1v1 RTS and a 5v5 FPS. A genre crate owns its draft and its match.

## Moddable data

Regions, leagues, teams and the calendar come from packages. The specs for those features define the formats.

## Screens

None yet. Mockups follow once the design sessions end.

## Scenarios

### LOOP-001: Continue stops at the next thing that needs the user

- **Given** nothing needs the user today or tomorrow, and a match is due the day after
- **When** the user chooses Continue
- **Then** the game plays both days and stops on the day of the match

### LOOP-002: A delegated job doesn't stop time

- **Given** the user has delegated a job to the assistant, and nothing else needs the user
- **When** that job comes up while time moves forward
- **Then** the assistant does it, and time doesn't stop for it

### LOOP-003: Being fired doesn't end the save

- **Given** the user is in charge of a team
- **When** the board fires them
- **Then** the user has no team, the same world carries on, and they can accept a job at another team

## Open questions

1. **Real or invented leagues?** Riot's policy bans its trademarks and game content in other games. Recommended: ship invented leagues with the same structure as LCK, LPL, CBLOL, LCS and LEC.
2. **What is a season?** Recommended: three splits, each followed by an international event, with every format defined as data.
3. **What can the user do between the games of a series?** Recommended: talk to the team, change the plan, substitute and draft. Nothing during a game.
4. **What does the user see during a game?** Recommended: a live map with commentary, with speed controls and a skip.
5. **How does delegation work?** Recommended: each job is set to "me", "suggest to me" or "delegate", and the result depends on the staff member's skill.
6. **Can a team go bankrupt?** Recommended: money is real from the first version, and debt gets the user fired before it closes a team.
7. **How does a career start?** Recommended: create a coach with a background, then choose any team or start unemployed.
8. **What is a placeholder?** Recommended: a simple rule that works, never a button that does nothing.
