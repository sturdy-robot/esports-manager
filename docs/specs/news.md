<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Inbox and news

- **Prefix:** `NEWS`
- **Status:** Accepted

## Summary

How the world tells the user what happened. Things that need an answer never mix with things to read.

## Rules

- The **inbox** holds what needs the user, such as a player who wants to talk, an offer or a match day. Only the inbox stops **Continue**.
- The **news page** holds results, transfers, new patches, awards and satirical stories.
- News never says anything about a player's private life, and never uses a real name, nickname or logo.

### Ownership

`domain` owns both. A genre crate adds its own kinds of news, such as patch notes.

## Moddable data

Packages define news stories and when they appear, in each language.

## Screens

None yet. Mockups follow once the design sessions end.

## Scenarios

### NEWS-001: News doesn't stop time

- **Given** a day with ten news stories and an empty inbox
- **When** the user continues
- **Then** time doesn't stop for the news

### NEWS-002: The inbox stops time

- **Given** a player asks to talk tomorrow
- **When** the user continues
- **Then** the game stops tomorrow with that message in the inbox

## Open questions

None.
