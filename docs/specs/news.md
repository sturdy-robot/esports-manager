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
- An article about a match is [put together from excerpts](#how-an-article-is-put-together). A satirical one is a story written as a whole, because its joke needs a build-up.
- **An excerpt fits when something happened in the match.** What can happen, from the rarest to the most common:

| Event | When it fits |
|---|---|
| `Upset` | The winner had a chance below 35% |
| `WinningStreak` | The winner has won at least three matches in a row |
| `LosingStreak` | The loser has lost at least three matches in a row |
| `Leader` | The winner is first in the table after all matches of the day, in a stage with a table, and has played at least three matches in it |
| `Bottom` | The loser is last in that table, and has played at least three matches in it |
| `Close` | The last possible game decided it, in a match of more than one game |
| `Revenge` | The loser had won the last match between the two, in any tournament of this career |
| `WonAgain` | The winner had also won that match |
| `Sweep` | The winner lost no game, in a match of more than one game |

It can also fit what happened inside the games, from their [record](match.md#what-a-game-leaves-behind):

| Event | When it fits |
|---|---|
| `Pentakill`, `QuadraKill` | A player got one |
| `Comeback` | The winner of the last game had been behind by at least 5,000 gold |
| `BestPlayer` | The best player of the match has the mark "excellent" or "perfect" |
| `Deathless` | The best player didn't die in the whole match |
| `BadDay` | The worst player of the match has the mark "terrible" |
| `Quick`, `Long` | The longest game took less than 25 minutes, or more than 42 |
| `Bloody`, `Quiet` | A game had more than one kill a minute, or fewer than one every three minutes |
| `Ordinary` | None of these, and no upset |

- An article keeps its excerpts, its scene and what happened. Its words follow the game's language, so they change when the user changes it. They also [follow the gender](packages.md#words-that-follow-a-name) of a team's name, as Portuguese needs.
- The first version writes about matches, and satire. The other kinds of news come with what they are about, such as transfers and patches.

### Regions and sides

- **A portal belongs to a region, or to the whole world.** The user reads the portals of the region where they work now, and the worldwide ones. When they move to another region, its portals take over. Old articles stay as they were.
- A portal writes mostly about its own region. It also reports the biggest news of the others, such as who won a league or a big upset.
- **When a team of its region plays one from another region, the portal tells the match from its own team's side,** whether it won or lost. Between two teams of its region, or two from elsewhere, it takes no side.
- **How a portal takes a result depends on what people expected, and that comes from how strong the teams are.** A win by the weaker team is a big moment. A win by the favourite is a normal day, and a defeat of the favourite is a bad one. No rule names a region. In the base world, Brazilian portals celebrate a win over a Korean team, and Korean portals are hard on a team that loses to a Brazilian one. In a mod where Brazil is the strongest region, it is the other way round.
- The text follows the game's language, not the region's. Someone who plays in Korea with the game in English reads Korean portals in English.

### How an article is put together

- **An article has a title, a summary and one to five paragraphs, and each is an excerpt of the same portal.** So each portal keeps its own voice.
- Every paragraph has one job:

| Part | What it does | How many |
|---|---|---|
| `Opening` | Gets the reader in | None or one, always first |
| `Result` | Says who beat whom, and the score | Always one |
| `Detail` | Tells one thing that happened, and what it means | Up to two |
| `Aside` | Wanders off for a moment | None or one |
| `Ending` | Stops | None or one, always last |

- No article has more than five paragraphs, so the longest shapes leave one out. A part that nothing fits is left out too.
- Articles have different shapes. Some start with the result and some with an aside, and some stop without an ending. At most half of the shapes have an aside, so the same kind of joke doesn't get old.
- **The title is about something that happened.** An upset always comes first. Next come a streak, the top or the bottom of the table, a close match and a revenge, which take turns, because some of them last for weeks. Everything else gets a title that fits any match, or one about a sweep or another win over the same team.
- A paragraph also tells what the title is about, if the portal has one for it. The article's scene follows the title.
- **A match with something remarkable in it gets a paragraph about that.** One about the table or the next match comes after it. An ordinary match may be called ordinary, or boring.
- An article can praise or criticise how someone played. It never goes beyond the match.
- **Each thing is told once.** After a paragraph about a streak, no other one is about that streak. The summary never repeats the title's event.
- An excerpt can say what it doesn't go with. "They looked relieved" isn't for a team with five wins in a row.
- **A joke can continue.** An ending can come after another excerpt, and then it only appears in an article that has the first. If the article has an ending and this one fits, the joke always continues.
- Of the excerpts that fit, the game takes the one it used longest ago. Portals that can write about the match take turns in the same way.
- An excerpt can be **harsh** on the loser. A user whose background has **harsher news** gets the harsh ones first when their team loses, during their first season. Nobody else gets one about their own team.
- An article is in one language. If one of its excerpts isn't in the user's language, all of it is in English, or else in the first language that all of them have.

### Ownership

`domain` owns both. A genre crate adds its own kinds of news, such as patch notes.

## Moddable data

Packages define excerpts, with when each one fits, and satirical stories, in each language. They also define portals and scenes. The [packages spec](packages.md#excerpts) has the format, so a mod can add all four.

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

### NEWS-013: Excerpts take turns

- **Given** four openings that fit the same matches, and four of those matches
- **When** their articles appear
- **Then** no opening appears twice

### NEWS-014: A harsh excerpt needs the background

- **Given** two users whose teams lost the same way, and only one has the **Harsher news** background
- **When** the articles appear
- **Then** only that user's article can have a harsh excerpt

### NEWS-015: An article follows the language

- **Given** an article the user has read in English
- **When** they change the game to Portuguese
- **Then** the same excerpts appear in Portuguese

### NEWS-016: An article is in one language

- **Given** an article with one excerpt from a mod that is only in English
- **When** a user plays in Portuguese
- **Then** the whole article appears in English

### NEWS-017: Portuguese has the right article

- **Given** FURADA beat Refluxo, and a story with `{O|A $winner} venceu {o|a $loser}`
- **When** its article appears in Portuguese
- **Then** it says "A FURADA venceu o Refluxo"

### NEWS-018: An upset leads

- **Given** a team with a chance of 20% wins its third match in a row
- **When** the article appears
- **Then** the title is about the upset, and one paragraph is too

### NEWS-019: A thing is told once

- **Given** a team wins its fifth match in a row, and the portal has an opening, a detail and a title about a winning streak
- **When** the article appears
- **Then** at most one of its paragraphs is about the streak

### NEWS-020: A joke has its start

- **Given** an ending that comes after an aside
- **When** an article doesn't have that aside
- **Then** it never has that ending

### NEWS-021: An excerpt stays out of a match it doesn't suit

- **Given** a summary for any win, except in a winning streak
- **When** a team wins its fourth match in a row
- **Then** the article never has that summary

### NEWS-022: A match always has its result

- **Given** any match that gets an article
- **When** the user opens it
- **Then** exactly one paragraph says who won, who lost and the score

### NEWS-023: A long streak doesn't always lead

- **Given** a team first in the table that wins its fourth, fifth and sixth match in a row, and a portal with titles about the streak and about the table
- **When** the articles appear
- **Then** the titles take turns between the two

## Open questions

1. Today a harsh excerpt about the user's own team needs the **Harsher news** background. Should a portal also be harsh when the user's team was the favourite and lost to a team from another region? Recommended: yes, for any user, because that is what makes a strong region feel demanding.
2. Regions get their own portals as their leagues are added. Until then, should the portals of the base world stay as they are? Recommended: Menos Esports, Bode Esports and Diário da Moita belong to Brazil, and The Frenemy and Comma Esports to the whole world.
