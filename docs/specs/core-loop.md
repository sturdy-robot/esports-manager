<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Core loop

- **Prefix:** `LOOP`
- **Status:** Accepted

## Summary

What the user does from one day to the next, and what the game is trying to be good at. Every other spec builds on this one.

The game is about people first and the draft second. When two systems compete for time or attention, that order decides.

## Rules

### Role

- The user is both head coach and general manager of one team.
- The user can delegate a task to their assistant by pressing a button, including taking part in a match. The button hands over that one task only. The result depends on how good the assistant is at it. Each feature's spec says which of its tasks can be delegated.
- How long a season takes to play therefore depends on how much the user delegates, so the game has no target length.
- The board sets goals and judges the user on them.

### Time

- One turn is one day. A day has three slots: morning, afternoon and night.
- Scrims, solo queue, streaming and rest compete for those slots.
- **Continue** moves time forward to the next thing that needs the user. On a match day it becomes **Play match**, as the [match spec](match.md) says. The [inbox spec](news.md#messages) says what it does with unanswered messages.

### Season

- A season has three splits. Each split is followed by an international event.
- The main transfer window opens between seasons. A short one opens between splits.
- Each league has its own format, and every format is package data, so a package can recreate an older season.
- The game simulates every league, not only the user's.

### Matches

- The user's work happens before the match: studying the opponent, preparing a strategy and drafting.
- Between the games of a series, the user can talk to the team, change the plan, substitute players or move them to another role, and then draft.
- Text commentary shows the game. A 2D map comes later and adds to the commentary instead of replacing it.
- The user can't act during a game. Its result depends on how both teams execute. The user is meant to feel helpless at times.

### Career

- The user creates a coach with a name, a nationality and a background, such as former pro or analyst. The background sets their reputation and how players first treat them.
- They then choose any team, or start unemployed.
- The board can fire the user. The world carries on, and other teams can offer the user a job.

### Money

- Money is real from the first version, and a team can go bankrupt. The [finance spec](finance.md) defines the rules, and no code moves money before it is accepted.

### World

- The first version has five leagues inspired by LCK, LPL, CBLOL, LCS and LEC.
- Team names, logos, player nicknames and full names are satirical and refer to real ones. A fan recognises a team by its stylised name, its colours and the idea of its logo. The game never uses a real name, nickname or logo, and never traces one. Packages can replace them all.
- **A player's portrait can hint at the real one** with the same kind of hair, glasses, beard and skin tone. The face is always invented, and nobody traces a photo. If a portrait looks too close to a real person, an invented one takes its place.
- News can include satirical references too.

### First playable version

- One genre, MOBA, played over whole seasons in those five leagues.
- It has New Game, Load Game, Settings, schedules, scrims, practice, talking to players, talent discovery in solo queue, and transfers.
- A feature can start as a placeholder: the simplest version that works, even if its result is random. A button that does nothing isn't a placeholder. No feature in this list is postponed to a later version.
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

### LOOP-002: A delegated task doesn't stop time

- **Given** the user has delegated a task to the assistant, and nothing else needs the user
- **When** that task comes up while time moves forward
- **Then** the assistant does it, and time doesn't stop for it

### LOOP-003: Being fired doesn't end the save

- **Given** the user is in charge of a team
- **When** the board fires them
- **Then** the user has no team, the same world carries on, and they can accept a job at another team

### LOOP-004: Nothing changes a game once it starts

- **Given** a game between two teams has started
- **When** the user watches it to the end, or skips to the result
- **Then** the result is the same

## Open questions

None.
