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
- **Everyone has a page about them,** with their portrait, job, country, age, career, what they won and their last posts. The rest depends on the job:

| Job | What their page adds |
|---|---|
| Player | Everything in the [players spec](players.md), and a **Posts** tab |
| Streamer | Audience, favourite team, whether they want to play, and the deals the user can offer |
| Retired | Whether they might play again |
| Caster | Their style, the matches they cast next, and the user's matches they cast |
| Another team's coach | Their team's last matches, their record against the user, and how their teams play |

- How another coach's teams play stays hidden until the user's staff has watched enough of their matches.
- What a person thinks of the user, a team or a player shows as an arrow, as morale does, with one word. It never shows as a number.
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
- **Every person, fan, team and portal has a social page,** with a picture, a banner, a short text about them, how many follow them, and their own posts. A person's two pages link to each other.
- A name or a picture in the feed, the forum or an article opens the person's page. For a fan, a team or a portal, it opens the social page.
- A person's and a fan's social page shows what they think now, about up to three teams or players, with the reason.
- The user can answer a post on a social page as in the feed. Both use the same three answers a week.
- The game keeps the posts of this season and the last one, so saves stay small. Older posts go away when a new season starts.
- **The user can answer up to three posts a week,** such as calming angry fans or backing a player. An answer has a small effect on fans, or on one player's morale. Before the user chooses, each answer shows who it affects, and which way, with the arrows that morale uses.
- Likes and votes show what people think. The user can't give them.
- Social never stops **Continue**.
- Posts can change fans and morale a little. They never change a match.
- Posts can tease. They never hold hate, threats or anything about a private life.
- The words come from packages, so they work without the internet.

### Ownership

`domain` owns people, jobs, streamers' deals and social. A genre crate adds what people say about its own events, such as a draft. The rules work for a 1v1 RTS and for a 5v5 FPS.

## Moddable data

Packages define people and their jobs, the text and banner of each social page, casters' styles and catchphrases, fans, and posts with the event that causes them, in each language. A post that names an event the game doesn't know is a problem that `esm validate` reports.

## Screens

The [design language](../design/README.md#news) has the pictures of the feed and the forum. In a wide window, the list of threads and the open one are side by side. It also has [the pages of people and their social pages](../design/README.md#people). A portal's social page looks like a team's.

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

### COMM-009: A name leads to the person

- **Given** a streamer's post in the feed
- **When** the user opens their name
- **Then** their page appears, and it has a link to their social page

### COMM-010: A fan has only a social page

- **Given** a fan's comment in the forum
- **When** the user opens their name
- **Then** the fan's social page appears, with what they wrote before

### COMM-011: An answer on a social page counts

- **Given** a user with one answer left this week
- **When** they answer a post on a streamer's social page
- **Then** the feed says that no answers are left

### COMM-012: Old posts go away

- **Given** posts from this season, the last one and the one before
- **When** the user opens a social page
- **Then** it has the posts of this season and the last one

### COMM-013: Another coach's habits start hidden

- **Given** a coach whose matches the user's staff hasn't watched
- **When** the user opens their page
- **Then** it says that nobody has watched them enough to know how their teams play

## Open questions

- **How many matches must the staff watch to know how another coach's teams play?** Recommendation: five, because a league's round gives most teams seven. The [staff spec](staff.md) owns who watches.
