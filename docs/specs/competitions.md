<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Competitions and calendar

- **Prefix:** `COMP`
- **Status:** Accepted

## Summary

The leagues, the international events and the year they fit into. The [research](../research/season-2026.md) describes the real 2026 season we start from, and [another page](../research/older-seasons.md) the promotion, relegation and points of older ones. The game and this spec call leagues and events tournaments.

## Rules

### Leagues

- The base package has five leagues with the team counts, dates and playoff style of the real ones: 14 teams in the one based on the LPL, 10 each for the LCK and LEC, and 8 each for the LCS and CBLOL.
- A sixth league, based on the LCP of Asia-Pacific, comes after those five. It has 8 teams, from countries such as Vietnam, Taiwan and Japan.
- Unusual parts of the real formats, such as guest teams, are left out at first.
- They have names of their own:

| Based on | In the base world |
|---|---|
| CBLOL | CBLOKO, Campeonato Brasileiro LOKO |
| LCK | LOK, League of Korea |
| LPL | LOC, League of China |
| LEC | LOVE, League of Varied Europeans |
| LCS | LNA, League of North America |
| LCP | No name yet |
| First Stand | First Strand |
| MSI | MSIL, Mid-Season Intimidation League |
| Worlds | Global Championship |
| CBLOL's second division | Campeonato Desafinante, for mods with an older season |

- **A league has one of two levels: main league or second tier.** Academy teams play in the second tier. So do the academy leagues of older seasons. The base package has no second tier yet.
- CBLOKO's year has three parts: the CBLOKO Cup, Split 1 and Split 2.

### Building blocks

- A tournament has one or more splits, and a split is a list of stages: round robin, groups, Swiss or a bracket. Play-ins, single and double elimination are all brackets.
- A bracket lists its matches. Each side of a match is a seed, or the winner or loser of another match, so any shape can be written down. It also lists its final places.
- Each stage sets its dates and series length. Its draft rules and prizes come later, with the draft and with finances.
- A split has final places too: those of its last stage first, then the teams that fell in each earlier stage.
- Ties in the standings are broken by the results between the tied teams, then by game difference, then by one deciding game.

### Match days

- **In a round robin, every team plays every other team,** once for each time the package asks for. The package also gives the first day, the days of the week, and how many matches a day has.
- The game draws the order of the teams at random. The same save always gives the same draw.
- **Everyone knows the calendar of the current split, and nobody knows the next one.** A split's calendar comes out when the split before it ends. The first one comes out when the season starts.
- A stage whose teams come from another stage is drawn when that stage ends.
- Matches are played round by round. A day takes the next matches in that order, and skips one if either team already plays that day. So no team plays twice in a day, even when a round doesn't fit whole days.
- Each team comes first in half of its matches, or one more or less.
- The draw doesn't change how many days a stage needs. The game can check the dates of later stages before anyone plays.

- **The other matches of a day are played when it ends,** or together with the user's match.
- When the user's team has no match ahead, **Continue** stops every Monday. It never moves more than a year at once.

### Who plays where

- **Every stage lists where its teams come from,** in seed order. A source is a range of places, such as 1 to 4 of the regular season, or the champion of a split of another tournament.
- **Nothing says where a place leads.** The game works it out from those lists, and shows it in the table. Writing it twice would let the two disagree.
- A split uses the teams of its tournament, unless it has its own list. This is how a league can drop teams during a year.
- **A league can give points for the places in each split,** as older seasons did. "The best team on points that isn't in yet" is a source too.
- **A split that fills another tournament has to end before that one starts.** The draw comes out when the last of its teams is known. Two tournaments can't wait for each other.
- In one list, a team can't have two places. So a list can't take the champions of two splits of one league, because the same team could win both. Points solve this.
- **Promotion and relegation work the same way.** The list of next season's teams can take places 1 to 7 of this league and the champion of the one below. A promotion series is a bracket with teams from both. Without a list, the same teams play again.
- Every team of a league has exactly one place next season, in some league, or the package says that it leaves.
- These real rules are left out at first: the higher seed choosing its opponent, results carried from one stage to the next, draws for groups, and places won abroad that move others.

### From year to year

- The package defines the first season. **Each later season repeats its rules.**
- **A season begins on the start date of the world,** which is 4 January 2027 in the base package, and each later one as many weeks after it as its matches. Until that day, the game still shows the last season.
- Every match of the first season has to be in its first 52 weeks, or the next season would begin before it is played.
- With a new season, every table and every calendar starts again. What people feel and the runs of wins and losses go on.
- Every date in the world moves by the same number of weeks, so an event never comes before the league that fills it. Matches stay on the same day of the week.
- The number is the one that brings the first season's start closest to the same date in the new year. It is measured from the first season, so small differences don't add up: a year has 52 weeks, and now and then 53.
- A deciding game for a tie is played on the day of the last match, and it is a single game. **With more than two teams, they play one game at a time.** The first two are drawn. The loser gets the worst place, and the winner plays the next team. So nobody needs a second round.

### International events

| Based on | First Stand | MSI | Worlds |
|---|---|---|---|
| LCK | 2 | 2 | 4 |
| LPL | 2 | 2 | 4 |
| LEC | 2 | 2 | 3 |
| LCS | 1 | 1 | 3 |
| CBLOL | 1 | 1 | 2 |
| **Teams** | **8** | **8** | **16** |

- Worlds starts with a Swiss stage. It has no play-in.

These are the places until the sixth league is there. With it, each event has the places of the [real one](../research/season-2026.md): 8 teams in the first, 11 in the second and 19 in the last, which then starts with a play-in of four teams for the 16th place of the Swiss stage.

- **Which place goes to which stage is package data,** like every other source. A package for 2025, when the format was different, only changes those lists.

### The break in December

- Players are on break. There are no matches, and almost no team accepts a scrim. Transfers and tryouts continue.

### When the user's team is out

- Rest, practice, scrims and tryouts continue. The user can follow the events they missed.

### Ownership

`domain` owns stages, standings and the calendar. A 1v1 RTS league uses the same blocks.

## Moddable data

Packages define tournaments, splits, stages, dates, places and points, with a name, an optional full name and a logo. The [package format](packages.md#tournaments) has an example. The game refuses a tournament where the numbers don't fit, such as a 16-team stage that receives 15 teams, and names the stage.

## Screens

"Tournaments" is a place in the sidebar, and it holds the leagues too.

| Screen | Wide | Compact |
|---|---|---|
| All tournaments | [list](../design/mockups/tournaments-dark.webp), [light](../design/mockups/tournaments-light.webp) | [list](../design/mockups/tournaments-compact-dark.webp) |
| All tournaments, with a second tier | [dark](../design/mockups/tournaments-levels-dark.webp) | [dark](../design/mockups/tournaments-levels-compact-dark.webp) |
| Two teams of the user in one league | [dark](../design/mockups/tournament-two-teams-dark.webp), [light](../design/mockups/tournament-two-teams-light.webp) | |
| The year | [dark](../design/mockups/tournaments-year-dark.webp) | The list only |
| A league's regular season | [dark](../design/mockups/tournament-table-dark.webp), [light](../design/mockups/tournament-table-light.webp) | [dark](../design/mockups/tournament-table-compact-dark.webp) |
| All its match days | [dark](../design/mockups/tournament-days-dark.webp) | |
| A play-in | [dark](../design/mockups/tournament-play-in-dark.webp) | |
| Playoffs | [dark](../design/mockups/tournament-playoffs-dark.webp), [light](../design/mockups/tournament-playoffs-light.webp) | [light](../design/mockups/tournament-playoffs-compact-light.webp) |
| An international event | [light](../design/mockups/tournament-event-light.webp) | [light](../design/mockups/tournament-event-compact-light.webp) |
| A league with relegation | [dark](../design/mockups/tournament-relegation-dark.webp) | |

- **The name of a tournament is a link to its page wherever it appears,** with its logo where there is room. In a sentence of the top bar it is only the link.
- The user's own league and team are marked. A league shows only its name and full name, without a line about the user's team. The line under the team in the top bar links to its league.
- **When the world has a second tier,** the list starts with the user's own leagues and the team that plays in each. Below, the user chooses between main leagues and second tier.
- When two teams of the user are in the same league, the table and the match days mark both.
- The table is split into groups by where the places lead. Each has an icon and words, never only a colour.
- Opening a tournament shows its current split and stage. Beside the table are the next match day and the last one.
- A stage without matches yet says when it is played, and why it has none: its teams come from another stage, or its calendar isn't out.
- A place nobody has won yet has an empty box, and says what decides it.
- A bracket is drawn with lines only where it fits at the user's text size. Otherwise, and always on compact, it is a list of matches by round, upper and lower apart.
- A bracket is there as soon as the calendar of its split is out. Its matches get their names from its shape. With a second chance, they are the rounds of an upper and a lower bracket. In a play-in, they are the places that meet, such as "5th against 6th". So a mod's bracket has names too. Matches with the same name also get a letter, such as "Semifinal A".
- Under a bracket, a few short facts say how it works, such as how many places it gives and who can lose once.
- The matches of a bracket on one day start three hours apart, from 13:00.
- During a play-in and the playoffs, Home and the result of a match keep the table of the regular season, because it says where each team came from.
- While the user's team is in a play-in or in the playoffs, the top bar names that stage in place of a table place.
- A screen reader gets the bracket as that list, and the year as a list of names and dates.
- It never shows a chance to win.

## Scenarios

### COMP-001: Places fill from the league results

- **Given** a finished third split
- **When** Worlds is set up
- **Then** it has 16 teams, with each league's number of places from the table

### COMP-002: Numbers that don't fit are refused

- **Given** a package whose 16-team Swiss stage receives 15 teams
- **When** the game loads it
- **Then** it refuses the package, and names the stage and both numbers

### COMP-004: Head to head comes first

- **Given** two teams with the same record, where one beat the other and has a worse game difference
- **When** the standings are made
- **Then** the team that won their match is ahead

### COMP-003: Life goes on after an early exit

- **Given** a team with no matches left in a split
- **When** the user continues
- **Then** its weekly plan still runs, and time doesn't stop for other teams' matches

### COMP-005: The table says where places lead

- **Given** a league whose playoffs take places 1 to 4 of the regular season, and whose play-in takes 5 to 8
- **When** the user opens its table
- **Then** the first four are under "Playoffs", and the others under "Play-in"

### COMP-006: One down, one up

- **Given** a league of 8 whose next season takes its own places 1 to 7 and the champion of the second division
- **When** the next season starts
- **Then** it has 8 teams, and last season's champion of the second division is one of them

### COMP-007: A team without a league

- **Given** a package in which place 8 of a league isn't in any list for next season, and isn't marked as leaving
- **When** the user validates it
- **Then** the problem names the league and the place

### COMP-008: Points decide a place

- **Given** a champion who already has a place at an event, and a second place for the best team on points
- **When** the champion also has the most points
- **Then** the second place goes to the next team on points

### COMP-009: The next year

- **Given** a season whose first match is on Saturday, 16 January 2027
- **When** the next season starts
- **Then** its first match is on Saturday, 15 January 2028
- **And** in 2030 it is on Saturday, 19 January, 53 weeks after that of 2029

### COMP-010: A stage that needs a later one

- **Given** a package whose play-in takes teams from the playoffs, which come after it
- **When** the user validates it
- **Then** the problem is on the play-in's source

### COMP-011: Nobody plays twice in a day

- **Given** a round robin of 10 teams with 2 matches a day
- **When** its match days are made
- **Then** no team has two matches on the same day, and every team has met the other 9

### COMP-012: The same save has the same draw

- **Given** two careers that start from the same world with the same seed
- **When** a split's calendar comes out
- **Then** every stage has the same matches on the same days in both
- **And** a mod that adds another tournament doesn't change them

### COMP-013: The next split stays unknown

- **Given** a league with three splits
- **When** the season starts
- **Then** the first split has its matches and their days
- **And** the other two have none until the split before them ends

### COMP-014: The same save has the same results

- **Given** a career that goes back to its first day
- **When** the same teams play the same matches with the same line-ups
- **Then** every result is the same as before
- **And** a mod that adds another tournament doesn't change them

### COMP-015: A tie that nothing breaks

- **Given** three teams with the same record that beat each other in a circle, with the same game difference
- **When** the last match day of the stage ends
- **Then** two of them play a deciding game on the same day, its loser gets the worst of the three places, and its winner plays the third team
- **And** the day goes on until the user has played the game of their own team

### COMP-016: The next stage has its teams

- **Given** a league whose playoffs take the best four of the regular season and two of the play-in
- **When** the play-in ends
- **Then** the matches of the playoffs whose teams are known have them, and each other match gets its teams when the one before it ends

### COMP-017: A bracket before its teams are known

- **Given** a play-in for places 5 to 8 that gives two places in the playoffs
- **When** the user opens it during the regular season
- **Then** each match has its name and its day, and each empty box says which place, or which match, decides it
- **And** it says that places 5 and 6 can lose once, and that places 7 and 8 must win twice

### COMP-018: The user's match in the playoffs

- **Given** the user's team in a semifinal
- **When** the user opens Home, or plays the match
- **Then** it is called a semifinal of the playoffs, and each team has its place from the regular season
- **And** the result says what comes next: another match with its name and day, a place in a later stage, the title, or the end of the split

## Open questions

1. Which places start in the play-in of the last event? The organiser's page doesn't say. A summary of a news site says the second place of CBLOL and the third ones of LEC, LCS and LCP, with all four of the LCK in the Swiss stage. Recommended: read the event's rules before that league is built.
