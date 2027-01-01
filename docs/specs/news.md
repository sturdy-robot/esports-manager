<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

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

### Messages

- Every message that needs an answer has a last day, and says what happens if the user doesn't answer. A match day has neither, since **Play match** is its answer.
- A message stops **Continue** on the day it arrives. After that it stops **Continue** only on its last day.
- When a message is on its last day, **Continue** opens it instead of moving time forward. If the user chooses **Continue** again, the game asks once whether to leave those messages unanswered, and names what each one will cause. If the user agrees, time moves forward and each effect happens.
- The user can leave talks and scrim requests to the assistant. They can't leave sponsor deals, transfers or job offers, because those commit the team's money or the user's career.
- The inbox also keeps the user's promises, and the messages they answered with what came of them. The [talks spec](talks.md#promises) defines promises.

### Articles

- The news page has three tabs: **Articles**, **Feed** and **Forum**. The [community spec](community.md#social) describes the last two. The menu shows no unread number for news.
- **Every article comes from a portal,** which has a name, a logo and the kinds of news it writes. The base world has five:

| Portal | What it writes |
|---|---|
| Menos Esports | Results, with dry jokes |
| The Frenemy | Interviews and opinions |
| Bode Esports | Rumours and transfers |
| Comma Esports | World news, patches, and results without jokes |
| Diário da Moita | Satire |

- **Every article has a picture:** a drawn scene, with the logos and the score, one logo or a person's picture on top. The scene takes the main colours of the teams in the story, so the same one looks different each time. The teams and the score are in the order of the match, as everywhere else in the game. The words start with the winner's score.
- Each scene is for one kind of news: results, transfers, rumours, patches, awards, interviews, satire, or the community. A scene can also be for one event, such as a comeback, and the game prefers it when that happens.
- Between scenes that fit equally, the game takes the one it used longest ago. An article keeps its scene for good.

### Which articles appear

- When the user's team has played, one article is about that match. A day with other matches in the user's league also gets one about the most surprising of them, the one whose winner had the lowest chance. The game never shows that chance. Both come out with the results, and have the date of the match. The user's match leads.
- Each day also has a 1 in 7 chance of a satirical article.
- **An article tells a story that fits what happened.** What can happen in a match:

| Event | When it fits |
|---|---|
| `Win` | Any match |
| `Sweep` | The winner lost no game, in a match of more than one game |
| `Close` | The last possible game decided it, in a match of more than one game |
| `Upset` | The winner had a chance below 35% |
| `WinningStreak` | The winner has won at least three matches in a row |
| `LosingStreak` | The loser has lost at least three matches in a row |
| `Leader` | The winner is first in the table after all matches of the day, in a stage with a table, and has played at least three matches in it |

- The game prefers the stories of a rarer event: `Upset`, then the streaks, `Leader`, `Close`, `Sweep` and `Win`. Of the stories that fit equally, it takes the one it used longest ago.
- A story can be **harsh** on the loser. A user whose background has **harsher news** gets a harsh story when their team loses and one fits, during their first season. Nobody else gets one about their own team.
- An article keeps its story, its scene and what happened. Its words follow the game's language, so they change when the user changes it. They also [follow the gender](packages.md#words-that-follow-a-name) of a team's name, as Portuguese needs.
- The first version writes about matches, and satire. The other kinds of news come with what they are about, such as transfers and patches.

### Ownership

`domain` owns both. A genre crate adds its own kinds of news, such as patch notes.

## Moddable data

Packages define news stories and when they appear, in each language. They also define portals and scenes. The [packages spec](packages.md#stories) has the format, so a mod can add all three.

## Screens

The [design language](../design/README.md#inbox) has the pictures of the inbox and [of the news page](../design/README.md#news). In a wide window, the list and the open message are side by side. In compact, each message has its own page. An article always has its own page, with more from the same portal beside it.

## Scenarios

### NEWS-001: News doesn't stop time

- **Given** a day with ten news stories and an empty inbox
- **When** the user continues
- **Then** time doesn't stop for the news

### NEWS-002: The inbox stops time

- **Given** a player asks to talk tomorrow
- **When** the user continues
- **Then** the game stops tomorrow with that message in the inbox

### NEWS-003: Continue opens a message on its last day

- **Given** a message whose last day is today
- **When** the user chooses Continue
- **Then** the game opens that message, and the day stays the same

### NEWS-004: The game asks before it leaves messages unanswered

- **Given** Continue has opened a message on its last day, and the user hasn't answered it
- **When** the user chooses Continue again
- **Then** the game asks once, and names what will happen for each message on its last day

### NEWS-005: Leaving a message unanswered has its effect

- **Given** the game asks whether to leave a player's talk unanswered
- **When** the user agrees
- **Then** time moves forward, and the talk has the effect of being ignored, once

### NEWS-006: A later last day doesn't stop time

- **Given** an offer that arrived yesterday, with its last day on Friday, and nothing else needs the user today
- **When** the user chooses Continue on Wednesday
- **Then** time moves forward

### NEWS-007: Some messages are only for the user

- **Given** a sponsor deal, a transfer and a job offer in the inbox, and a team with an assistant coach
- **When** the user opens each one
- **Then** none of them can be left to the assistant

### NEWS-008: A story's picture fits what happened

- **Given** a match that a team won after being far behind, and a scene for comebacks
- **When** its article appears
- **Then** the article shows that scene, in the main colours of both teams

### NEWS-009: Scenes take turns

- **Given** three scenes for transfers, and three transfers with nothing special about them
- **When** their articles appear
- **Then** each one has a different scene

### NEWS-010: An article keeps its scene

- **Given** an article the user has read
- **When** the user saves, loads and opens it again
- **Then** it shows the same scene

### NEWS-011: The user's match gets an article

- **Given** the user's team has a match today
- **When** the match is over
- **Then** the news has one article about that match, from a portal that writes about results

### NEWS-012: The most surprising match gets an article

- **Given** three other matches in the user's league today, won by teams with chances of 70%, 45% and 30%
- **When** the day ends
- **Then** the news has one article about the third match, and none about the other two

### NEWS-013: Stories take turns

- **Given** four stories for the same event, and four matches where nothing else fits better
- **When** their articles appear
- **Then** each one tells a different story

### NEWS-014: A harsh story needs the background

- **Given** two users whose teams lost the same way, and only one has the **Harsher news** background
- **When** the articles appear
- **Then** only that user's article can be harsh

### NEWS-015: An article follows the language

- **Given** an article the user has read in English
- **When** they change the game to Portuguese
- **Then** the same story appears in Portuguese

### NEWS-016: A story without the user's language

- **Given** a story from a mod, written only in Korean and English
- **When** a user plays in Portuguese
- **Then** the article appears in English

### NEWS-017: Portuguese has the right article

- **Given** FURADA beat Refluxo, and a story with `{O|A $winner} venceu {o|a $loser}`
- **When** its article appears in Portuguese
- **Then** it says "A FURADA venceu o Refluxo"

## Open questions

None.
