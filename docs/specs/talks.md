<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Talks

- **Prefix:** `TALK`
- **Status:** Accepted

## Summary

How the user talks to players and what comes of it. Two Openfoot Manager bugs shaped this spec: the match never read morale, so the half-time talk did nothing, and a talk could be repeated to farm morale.

## Rules

### 1on1s

- The user picks a topic, then an approach: listen, encourage, be direct or demand more.
- The result depends on the player's personality, their trust in the user and their situation. No approach is always right.
- The user sees the reaction in words, not numbers.
- A talk must change something in matches, practice or contract talks. A test proves each effect.

- **Each approach suits some people and annoys others:**

  | Approach | Works better with | Works worse with |
  |---|---|---|
  | Listen | Team players | Ambitious people |
  | Encourage | Proud people | Hard-working people |
  | Be direct | Hard-working people | Hot-headed people |
  | Demand more | Ambitious people | Proud people |

- The situation counts too. After losses, listening and encouraging are safer, and demanding more is a risk. After a surprise win, being direct is a risk.
- A player who trusts the user takes any approach better.
- **No answer is certain.** A player has better and worse days. The user never sees which, and it counts the same for every approach. A coach who knows a player well, and has some of their trust, still sees about 1 talk in 14 end cold. One who guesses sees about half of them fail.
- **A talk has one of four outcomes.** These are the usual numbers. Each time they are [up to a quarter bigger or smaller](players.md#condition):

  | Outcome | Morale | Trust |
  |---|---|---|
  | Great | +20 | +8 |
  | Good | +10 | +4 |
  | Cold | −5 | −3 |
  | Bad | −15 | −8 |
  | No answer | −10 | −10 |

- The user can delegate a 1on1 to the assistant. The player then trusts the assistant more, not the user.

### Talks that the user starts

- **The first one is about a provocation.** When a rival [provokes](press.md#how-the-target-reacts) a player of the user's team, the user can start a 1on1 below the article, once, until the match.
- Encouraging works better than usual in it. Demanding more works worse if the provocation hurt the player.
- It is over at once. The inbox keeps it with the other talks, as trash talk from the rival's team.
- After two in a day, the next one waits until tomorrow. The user can still start it if the match isn't over by then.
- These talks don't stop a player from coming to the user in the same week.
- The other topics that the user can pick come later.

### Team talks

- The user can talk to the whole team once after every game of a match.
- Between games, the talk changes morale before the next game starts. It can lift the team or make things worse, and each player reacts in their own way.
- After the last game it is the **final team talk**, with its own approaches. After a win they are celebrate, praise a player, stay grounded or point out mistakes.
- The final team talk changes morale only. The match is over, so nothing else can change.
- The user can skip a team talk. Delegating the match delegates its team talks too.

### Limits

- The user can start two 1on1s a day. A talk that a player starts doesn't count, and neither does a team talk.
- Repeating a topic with the same player soon has no effect, and then annoys them.
- A talk or an answer takes effect once, even if the user presses the button twice.

### Players who come to the user

- A player can start a talk about playing time, a teammate, exhaustion, money or leaving. They can also talk about results: after three losses in a row, or after a win over a team with at least 5 OVR more.
- **The first version has only the two topics about results.** The others come with what they need, such as contracts. The button that leaves a talk to the assistant comes with the staff.
- A talk about results arrives in the [inbox](news.md) on the day after the match, from one of the starters. The user has three days to answer, and that day is the first.
- At most one player asks to talk in seven days.
- Ignoring them is an answer, and has its own effect.
- The user can settle a conflict between two players.

### Promises

- When the user promises something, the game tracks it with a deadline. The user can see every open promise.
- Breaking a promise costs trust.

### Ownership

`domain` owns talks and promises. They are the same in every genre.

## Moddable data

Packages define topics, the approaches of the final team talk and the lines people say, in each language. The two topics about results are part of the game until packages can have translations, as the game's own roles are.

## Screens

The [design language](../design/README.md#match-day) has the pictures of both team talks. 1on1s are on Home, in the [inbox](../design/README.md#inbox) and on the player's page.

## Scenarios

### TALK-001: The day's limit

- **Given** the user has started two 1on1s today
- **When** they try to start a third
- **Then** the game refuses and says they can talk again tomorrow

### TALK-002: Pressing twice counts once

- **Given** a talk waiting for the user's approach
- **When** the user sends the same choice twice
- **Then** its effect applies once

### TALK-003: Morale reaches the match

- **Given** two identical teams with the same draft, one with higher morale
- **When** they play many games against each other
- **Then** the team with higher morale wins more of them

### TALK-004: A broken promise costs trust

- **Given** the user promised a player a starting place by a date
- **When** that date passes and the player hasn't started
- **Then** the player's trust in the user falls, and the promise is marked as broken

### TALK-005: One team talk after each game

- **Given** the user talked to the team after the first game
- **When** they try to talk to the team again before the second game
- **Then** the game refuses, and they can talk again after the second game

### TALK-006: A team talk can backfire

- **Given** a team whose players react badly to being pushed
- **When** the user demands more after a lost game
- **Then** morale falls for at least one player before the next game

### TALK-007: The final team talk changes only morale

- **Given** a match that has ended
- **When** the user has the final team talk
- **Then** morale can change, and the result, the standings and the fans stay the same

### TALK-008: The right approach depends on the person

- **Given** two players who bring up the same losses, one ambitious and modest, the other easy-going and proud
- **When** the user demands more of both
- **Then** the first one reacts better than the second

### TALK-009: Three losses in a row

- **Given** the user's team has lost its last three matches, the last one today, and nobody has asked to talk in the last seven days
- **When** the next day comes
- **Then** one of its starters asks to talk about it, and time stops

### TALK-010: A surprise win

- **Given** the user's team beat a team with 5 OVR more today, and nobody has asked to talk in the last seven days
- **When** the next day comes
- **Then** one of its starters asks to talk about it

### TALK-011: Not again in the same week

- **Given** a player asked to talk three days ago
- **When** the team loses its fourth match in a row
- **Then** nobody asks to talk about it

### TALK-012: The first talks of a former assistant coach

- **Given** a former assistant coach who has answered two players
- **When** they answer a third on an ordinary day, with an approach that would just miss
- **Then** the talk is good, and the same answer to a fourth player is cold

### TALK-013: No answer is certain

- **Given** two players who are the same, and the same talk with each
- **When** the coach gives both the same answer, one on a good day and one on a bad day
- **Then** the talks can end differently

## Open questions

None.
