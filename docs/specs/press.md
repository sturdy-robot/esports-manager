<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Press and trash talk

- **Prefix:** `PRES`
- **Status:** Accepted

## Summary

What people say in public: the press conference after the user's matches, quotes in articles, and players who provoke each other. The game remembers who said what, and brings it back when the result proves them right or wrong.

## Rules

### The press conference

- There is one after each match of the user's team. The user takes part or sends the assistant.
- **How many questions depends on the match:** three after an ordinary one, four in a play-in or playoffs, and five after a final.
- Each question is about something that happened: a [storyline](storylines.md) of the match, a player, something said before it, or the next match. The biggest comes first. Each question is from a portal.
- **Nobody is asked about their own bad game,** and no question asks the user to blame a player.
- A question has three or four answers. Each shows what the user would say, who it affects and which way, without numbers.
- **The effects are small.** As in [talks](players.md#condition), each one is up to a quarter bigger or smaller.

  | Who | A usual effect |
  |---|---|
  | One player | 4 morale |
  | The whole team | 2 morale each |
  | Fans | 0.5% of them |
  | The board | One small step in how it feels, which never decides alone whether it fires the coach |
  | The other team | [More motivation](#motivation) |

- **One answer in eight doesn't work on a player.** Their morale then stays the same. The page afterwards shows what really changed.
- The same kind of answer about the same player has half its effect the second time in five press conferences, and none from the third.
- **"No comment" is always there.** It changes nothing once. From the second in one press conference, each one costs 0.5% of the fans.
- The user can leave at any time, and the assistant answers the rest.
- **The assistant answers for the team, and articles say so.** They choose by their own skill, and an answer has half its effect. Articles never say that the user said something the assistant said.
- A team without an assistant gives no answers when the user doesn't go. Articles then say that the team didn't talk to the press.
- A press conference takes effect once, even if the user presses twice. Closing the game in the middle keeps the answers given so far.

### Quotes in articles

- An article about a match can have up to two quotes, and at most one from each person. The Frenemy always looks for two, and the others for one.
- **Who speaks depends on what the match was about:**

  | The match was about | Who speaks |
  |---|---|
  | One player's good game | A teammate, the coach or that player |
  | A player's bad game | The coach or a teammate, about the match |
  | A result | The coach or a player of the winning team, and perhaps one of the losing team |
  | Something said before it | The one who was provoked or the one who provoked, even when the article is about the other team |

- A player who had a "bad" or "terrible" match isn't quoted, unless they provoked someone before it.
- After a match with something said before it, a quote about that comes before one about nothing in particular.
- The user's side comes from the press conference, word for word. When the user's answer fits the article, it comes before any other quote of the team.
- **Who speaks is someone of the team that the article is about.** That is the winner, unless the title is about the other team or one of its players.
- A quote about the article's own subject comes first. Of the others, the game takes the one it used longest ago, so the same words take long to come back.
- **Some quotes are only for people with that personality.** A modest player gives the credit to others, a proud one expected to win, and a hot-headed one complains about the mistakes even after a win.
- A sentence before each quote names the person and their role. A quote that isn't in the article's language stays out, with that sentence.
- **A quote says only what is true of the match.** It follows the same facts as any [excerpt](news.md#how-an-article-is-put-together). People can have opinions about themselves and their rivals.

### Trash talk

- **It is only about the game.** Never about looks, body, family, country, gender, money, health or private life. Nobody threatens anyone.
- It happens in the last three days before a match, or on the evening after a win. It is usually about the opponent in the same role. Nobody looks ahead to a match against a team on the day that the two met.
- **After a win, only the winners do it.** They need a better mark for the match than the rival in the same role, and both have to have played.
- **It is rare.** A league has about one a week, and about two during playoffs. A player does it at most once in 14 days, and nobody is the target twice in seven. Nobody else of their team is either. Two players provoke each other only once around the same match, so someone who was provoked before it and won doesn't start again after it. Before a match and after a win count together. An answer doesn't count as provoking someone.
- The user reads it from the leagues that their team plays in.
- One in four is about the whole other team. It always is when the player's team [always wins](#when-one-team-always-wins).
- **Personality decides who does it.** The higher someone's ego and temper, the more often. Someone modest or calm almost never does.
- These make it more likely:

  | Situation | Times as likely |
  |---|---|
  | The two teams are next to each other in the table | 2 |
  | Play-in or playoffs | 2 |
  | The player's team lost the last match between the two | 2 |
  | The player's team [always wins](#when-one-team-always-wins) | 3 |

- **Each one is an article.** It says when the two teams play or who just won, what the player said, and how their last match ended or how long a run is. After a win it comes out the same evening, apart from the article about the match. Nobody provokes anyone if no portal has words for it. A player of the user's team does it by the same rules.
- **The rival can answer in the same article.** Someone proud or hot-headed does in seven out of ten, someone modest or calm in two, and others in four. After a defeat, a rival who had a "bad" or "terrible" match doesn't.

### When one team always wins

- **A run counts from three wins in a row against the same team.** A win in a final counts as two, so two finals are enough.
- The winning side brings up the record, such as "We beat them in the last 3 finals". The number is always the real one.
- Either the player or the portal mentions the record, and never both in one article. With a run, nobody talks about the last match as well.
- The other side can answer. They admit the record if the player mentioned it, or provoke back.
- After a win, that match counts in the run.
- Two finals count even when other matches between the two came after them.
- **When the run ends, the other side gets the article.** Players of the winning side who had provoked them can admit it.
- A perfect game is one in which the losing team had no kills, towers or objectives. The winners can bring it up until the two meet again.

### How the target reacts

- A player who was provoked reacts by personality. Ambitious or hot-headed people get [motivation](#motivation). Calm people don't react. Everyone else has an equal chance of motivation, no reaction, or losing 4 morale.
- **When it is about a player of the user's team,** a card below the article has a line from them and how they took it. The user can talk to them about it once. This [1on1](talks.md#talks-that-the-user-starts) counts towards the day's [limit](talks.md#limits). The next press conference can ask about it.
- When it is about the user's whole team, the card says that everyone is more motivated. There is nobody in particular to talk to.
- A talk changes morale and trust, like any other. It never changes whether the player is motivated.
- **When a player of the user's team does it,** the team gains 0.5% of its fans, and the other team can get motivation. The card says when the other team will want revenge. The user can back the player, which gives them 4 morale, or ask them to tone it down. Then the player loses 2 morale, and doesn't provoke anyone for 28 days. The 28 days start on the day the user asks. The user can do one of the two, once. Both numbers [vary a little](players.md#condition).

### Motivation

- A motivated player plays with one more OVR point in the next match against the team that provoked them. After a defeat, that is the next one between the two in the same split. It doesn't add up, and it ends with that match or the split.
- Everyone in a team gets it when the whole team was the target, or when the user provoked them at a press conference.
- The user sees who is motivated in their own team. For another team they see only that it "will want revenge".
- **The card is there until the match is over.** After a win or a defeat, it is there until the user's team plays again, and doesn't say when the two teams meet. When the split has no more matches, it says that the split is over. Then nothing about it can change any more.

### The game remembers

- The game keeps who said it, about whom, when, and to which portal.
- After the match, [three facts](storylines.md#facts-about-a-player) tell whether the one who talked won or lost, and whether the one who was provoked had the last word. The article brings back the exact words, the few that the title of the first article had.
- **Only what was said before that match counts.** Older words don't come back, and neither do those from after a win.
- The one who talked and lost admits it. Someone proud may not.
- It forgets a quote when the season ends.

### Ownership

`domain` owns all of it, because a 1v1 RTS and a 5v5 FPS have the same interviews. The genre says which two players face each other, and what a perfect game is.

## Moddable data

Packages define quotes, questions and answers, in each language, in the same way as [excerpts](packages.md#excerpts). Each says who speaks and when it fits. An answer also says its kind of effect. How big the effects are is part of the game.

The game refuses a question without at least three answers, an answer with an effect it doesn't know, and a quote with a gap it can't fill.

## Screens

The [design language](../design/README.md#press-and-trash-talk) has the pictures.

- The invitation is on the result page, after the final team talk. Taking part and sending the assistant are equal choices.
- The question is the page's heading. Beside it are what was said before, and the list of questions with the user's answers so far. In compact, what was said comes after the answers, and the list isn't there, because the line at the top says which question this is.
- The last page lists what changed, with a name, what the user said and an arrow, and then the articles that quote the user.
- **Keyboard:** each question puts the focus on its heading. The answers are buttons, in order. "No comment" and leaving come last.
- **Screen readers** hear the question with its number, and each answer with who it affects and which way. A quote is announced as a quote, with the person who said it.

## What comes when

1. Quotes in articles, from what a game's record knows, and what a result leads to.
2. Trash talk, in three parts:
   1. Who provokes whom before a match, with the article. Someone can already lose morale. Motivation does nothing yet.
   2. Motivation, and what the user can do about it. The card below the article shows how the user's own player reacted.
   3. What the game remembers, and trash talk after a win.
3. The press conference, with its effects on morale and motivation.
4. Its effects on fans and the board, with [finance](finance.md) and the [board](board.md). Until then, no answer shows them.
5. Perfect games, with the match engine, because nothing knows about towers and objectives before it.

## Scenarios

### PRES-001: A final has more questions

- **Given** a regular match, a semifinal and a final
- **When** each one ends
- **Then** the press conferences have three, four and five questions

### PRES-002: The assistant answers for the team

- **Given** a user who sends the assistant to the press conference
- **When** an article has the team's side
- **Then** it says that the assistant said it, and never the user

### PRES-003: Leaving in the middle

- **Given** a press conference with four questions, and two answers from the user
- **When** the user leaves the rest to the assistant
- **Then** articles quote the user for the first two, and the assistant for the others

### PRES-004: Nobody has to explain their own bad game

- **Given** a match in which a player's mark was "terrible", and who hadn't provoked anyone
- **When** the press conference and the articles are ready
- **Then** no question is about that player's game, and no article quotes them

### PRES-005: The same praise wears off

- **Given** a user who praised the same player in the last two press conferences
- **When** they praise that player again
- **Then** the player's morale doesn't change

### PRES-006: An answer counts once

- **Given** a question
- **When** the user sends the same answer twice
- **Then** its effect applies once

### PRES-007: A quote is true

- **Given** a match without a multi kill or a comeback
- **When** its article has a quote
- **Then** the quote mentions neither

### PRES-008: Personality decides who provokes

- **Given** a league in which one player is proud and hot-headed, and another modest and calm
- **When** many splits pass
- **Then** the first one provokes rivals far more often than the second

### PRES-009: Trash talk stays rare

- **Given** a league of eight teams
- **When** many splits pass
- **Then** there is about one a week, no player does it twice in 14 days, and nobody is the target twice in seven

### PRES-010: Three finals in a row

- **Given** a team that beat the same opponent in the last three finals, and meets it in another one
- **When** one of its players provokes that opponent
- **Then** the article says that it won the last three finals between them

### PRES-011: The run ends

- **Given** a team with four wins in a row over an opponent, and a player who provoked that opponent before the fifth match
- **When** the opponent wins
- **Then** the article is about the end of the run, and brings back what the player said

### PRES-012: A provoked player plays better once

- **Given** two identical teams, and a hot-headed player whom the other team provoked
- **When** the two teams play twice
- **Then** the player has one more OVR point in the first match, and none in the second

### PRES-013: Asking a player to tone it down

- **Given** a player of the user's team who provoked a rival
- **When** the user asks them to tone it down
- **Then** the player loses a little morale, and provokes nobody for 28 days

### PRES-014: No assistant and nobody there

- **Given** a team without an assistant
- **When** the user doesn't go to the press conference
- **Then** articles say that the team didn't talk to the press, and nothing else changes

### PRES-015: A perfect game

- **Given** a game that ended with no kills, towers or objectives for the losing team
- **When** the article appears
- **Then** it says that it was a perfect game

### PRES-016: A question with two answers

- **Given** a package with a question that has only two answers
- **When** the game reads it
- **Then** the problem has the file, the line and how many answers a question needs

### PRES-017: Who said it

- **Given** an article with a quote
- **When** the user opens it
- **Then** the words before the quote have the person's name and role, and a screen reader announces a quote

### PRES-018: Talking to a player who was provoked

- **Given** an article in which a rival provokes a player of the user's team
- **When** the user talks to the player about it, and tries to do it again
- **Then** the talk changes morale and trust once, and the article shows what came of it

### PRES-019: Too late after the match

- **Given** an article about a provocation that the user did nothing about
- **When** the match is over
- **Then** the card below the article is gone, and the user can't talk about it, back the player or ask them to tone it down

### PRES-020: The exact words come back

- **Given** a player who said before a match that it would be easy
- **When** their team loses it
- **Then** the article about the match has the same words, and says who said them

### PRES-021: Either of the two can speak

- **Given** an article about a player who talked too soon
- **When** it has a quote
- **Then** it is from that player, or from the one they had provoked

### PRES-022: The winner has something to say

- **Given** a player whose team beat a rival today, and who had a better mark than the rival in the same role
- **When** they provoke that rival in the evening
- **Then** the article names the score, no text in it is from before a match, and nobody of the losing team starts one

### PRES-023: Time until the next match

- **Given** a player of the user's team whom a rival provoked after beating them
- **When** the days pass
- **Then** the card below the article stays until the user's team plays again, and doesn't name a day

### PRES-024: A rematch

- **Given** a player who was motivated by what a rival said after beating them
- **When** the two teams meet again in the same split, and then once more
- **Then** the player has one more OVR point in the first of the two matches, and none in the second

## Open questions

None.
