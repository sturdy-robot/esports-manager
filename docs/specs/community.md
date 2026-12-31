<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Community

- **Prefix:** `COMM`
- **Status:** Accepted

## Summary

The game is a love letter to the esports community, so its world has more than players. Coaches, staff, casters, streamers and retired legends live in it, and fans talk about what happens. The user's own matches are what people argue about.

## Rules

### People

- Everyone in the scene is a person with a nickname, a portrait, a country, a personality and one job at a time: player, coach, staff, caster, streamer, or retired.
- Every team has a head coach. In the user's team, that is the user.
- **People change jobs.** A retired player can become a caster, a streamer or a coach, or play again. A caster or a streamer can do the same.
- A person keeps their history when they change jobs. They remember the user, and people still know what they won.
- A return to playing is rare. It always gets a news story.
- The people of the base world are satirical nods to real ones, by the rules in [the core loop](core-loop.md). The jokes are kind. The game can play with someone's catchphrase or style, and never invents a scandal about them, insults them or touches their private life.

### Casters

- Each league has its own casters. Two of them comment on each match, as in [the match spec](match.md).
- A caster has a style, which changes the words of the commentary: what they notice, how excited they get and their catchphrases.
- **A caster never changes a match.** Their effect is on how it reads. A great play in a loud match can bring a player a few fans.

### Streamers

- A streamer has an audience, a favourite team and an interest in playing.
- The user can offer a streamer one of three deals:

| Deal | What the team gets | What it costs |
|---|---|---|
| Content creator | Fans every month, more merchandise sold and better sponsor offers | A salary |
| Event | Some fans once, for a watch party or a show match | One fee |
| Player | A popular player, if they are good enough | A player's salary, and they stream less |

- A streamer can say no. They look at the team's reputation, the money and whether they want to play at all.
- A content creator's mood follows the team. A long losing streak makes them bring fewer fans, and they can leave when their contract ends.
- AI teams sign streamers by the same rules.

### Social

- The feed and the forum are two tabs of the [news page](news.md#articles), beside the articles.
- **The feed** has short posts from fans, players, casters, streamers and teams.
- **The forum** has threads with comments and votes: one after each match of the user's league, and others about transfers, rumours and patches.
- **Every post comes from something that happened,** such as a draft, a comeback or a transfer. The game never makes up an event for a post.
- Fans are people too. The same ones return with their opinions, and remember what they said.
- **The user can answer up to three posts a week,** such as calming angry fans or backing a player. An answer has a small effect on fans, or on one player's morale. Before the user chooses, each answer shows who it affects, and which way, with the arrows that morale uses.
- Likes and votes show what people think. The user can't give them.
- Social never stops **Continue**.
- Posts can change fans and morale a little. They never change a match.
- Posts can tease. They never hold hate, threats or anything about a private life.
- The words come from packages, so they work without the internet.

### Ownership

`domain` owns people, jobs, streamers' deals and social. A genre crate adds what people say about its own events, such as a draft. The rules work for a 1v1 RTS and for a 5v5 FPS.

## Moddable data

Packages define people and their jobs, casters' styles and catchphrases, fans, and posts with the event that causes them, in each language. A post that names an event the game doesn't know is a problem that `esm validate` reports.

## Screens

The [design language](../design/README.md#news) has the pictures of the feed and the forum. In a wide window, the list of threads and the open one are side by side. A person's page has no pictures yet, and they come before any code.

## Scenarios

### COMM-001: A caster's style changes only the words

- **Given** the same match with the same seed, and two different pairs of casters
- **When** both are played
- **Then** the result and every event are the same, and the commentary is different

### COMM-002: A retired player becomes a coach

- **Given** a retired player who takes a job as a head coach
- **When** the user opens their page
- **Then** it shows their new job, and what they won as a player

### COMM-003: A streamer joins as a content creator

- **Given** a streamer who accepts a content creator deal
- **When** a month passes
- **Then** the team pays the salary and gains fans, and its line-up is the same

### COMM-004: A streamer doesn't want to play

- **Given** a streamer with no interest in playing
- **When** the user offers them a player deal
- **Then** they say no and give the reason, and the user can still offer the other deals

### COMM-005: A thread is about the real match

- **Given** the user's team lost a game after a lead of 8,000 gold
- **When** the user opens the match's thread
- **Then** a comment talks about the lost lead

### COMM-006: Social doesn't stop time

- **Given** a day with a hundred posts and an empty inbox
- **When** the user continues
- **Then** time doesn't stop for them

### COMM-007: Three answers a week

- **Given** a user who has answered three posts this week
- **When** they open another post
- **Then** they can read it, and the game says on which day they can answer again

### COMM-008: An answer says what it does

- **Given** a post the user can answer by promising a better match
- **When** they open the answers
- **Then** that answer shows that fans go up now, and down if the team loses

## Open questions

None.
