<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Storylines

- **Prefix:** `STRY`
- **Status:** Accepted

## Summary

What makes a match worth telling. A storyline is a situation that fans remember, such as an unbeaten team that loses to the last one. The [news](news.md) and the fans' posts tell them.

## Rules

- **A storyline is a set of facts that are all true for one match.** Nothing else decides it, so an article never says something that didn't happen.
- Packages define storylines. A mod can add one without any code, because it only puts facts together.
- A storyline is `Historic`, `Huge`, `Big` or `Small`. The biggest one leads the article, so a title always does. A second one can have a paragraph too.
- Between two of the same size, the one told longest ago about that team leads.
- **A storyline about a run comes back only when the run has grown by three or has ended.** So a team that always wins isn't the same news every week.
- A match without a storyline gets an ordinary article, and it may say that the match was ordinary or boring.
- **Fans and streamers talk about a `Huge` or `Big` storyline for a few days,** once the [feed](community.md) exists.
- **An article blames the team for a bad call, and never names the player.** Fans can name them in their posts.
- Every cause in an article comes from the match. Bad calls and tilt are in a game's [record](match.md#what-a-game-leaves-behind) because of the skills of the people who played.

### Facts about the teams

A number in parentheses can be changed in each storyline.

| Fact | When it is true |
|---|---|
| `Upset` | The winner had a chance below 35% |
| `WinnerWon(3)`, `LoserLost(3)` | That many in a row, with this match |
| `LoserHadWon(6)`, `WinnerHadLost(5)` | That many in a row before this match, which ended the run |
| `WinnerInTop(3)`, `LoserInTop(3)`, `WinnerInLast(3)`, `LoserInLast(3)` | The team's place before the match, in a stage with a table, after at least three matches |
| `WinnerFirst`, `LoserLast` | The team is first, or last, after all matches of the day, with at least three played |
| `LoserWonLast` | The loser had won the last match between the two |
| `WinnerWonLast(3)` | The winner had won the last ones between the two, that many in a row |
| `LoserHadWonAgainst(3)` | The loser had won the last ones between the two, that many in a row, and this match ended the run |
| `Rivals` | The two were next to each other in the table |

### Facts about what was at stake

| Fact | When it is true |
|---|---|
| `Final` | It decided the title |
| `LoserOut` | The loser can't go on in this split or event |
| `WinnerIn` | The winner made sure of a place in the next stage or event |
| `WinnerPlaysOn` | The winner plays another match of the same bracket |
| `WinnerWaits` | The same, and nobody knows yet against whom |
| `LoserLastChance` | The loser plays another match of the same bracket, and is out if it loses again |
| `LoserWasChampion` | The loser won the last edition |
| `FirstTitle`, `TitleAgain` | The winner won its first title here, or its second in a row |
| `LostFinals(2)` | The loser has now lost that many finals in a row |
| `LostFinalsToWinner(3)` | It was a final, and the loser has now lost that many of them in a row to this winner. Other matches between the two don't count |
| `Abroad` | It is an international event |
| `WeakerRegionWon` | The winner's region is weaker than the loser's. A region is as strong as its best teams |
| `LoserWasBestAtHome` | The loser is the champion or the leader of its own league |

### Facts about the series and its games

| Fact | When it is true |
|---|---|
| `OneGame`, `Series` | The match was a single game, or could have more than one |
| `Sweep` | The winner lost no game, in a match of more than one |
| `LastGame` | The last possible game decided it |
| `LoserLed(2)` | The loser was ahead by that many games |
| `Comeback(5000)` | The winner was behind by that much gold in the last game |
| `BadCall` | A decision of the losing team turned a game that it was winning. The record says which one, such as a Baron attempt |
| `Tilt` | The losing team won the first game and led the series, and then most of its players got worse from game to game |
| `Quick(25)`, `Long(42)` | A game ended before that minute, or after it |
| `Bloody`, `Quiet` | A game had more than one kill a minute, or fewer than one every three |
| `LeagueRecord` | The shortest, longest or bloodiest game of the season in this league, after at least 20 games |

### Facts about trash talk

They are about what a player says before a match or after a win, so they go only with each other, in an [excerpt or quote about trash talk](packages.md#trash-talk). A storyline, a scene and a text about a result can't have them. "Talker" is the player who provokes the rival.

| Fact | When it is true |
|---|---|
| `AboutPlayer`, `AboutTeam` | What the talker says is about the rival in the same role, or about the whole other team |
| `TalkerWonLast` | The talker's team won the last match between the two, and has no [run](press.md#when-one-team-always-wins) to talk about |
| `TalkerLostLast` | The talker's team lost the last match between the two |
| `TalkerWon(3)` | The talker's team won the last ones between the two, that many in a row |
| `TalkerWonFinals(2)` | The same, counting only the finals between the two |
| `BeforeFinal` | The match ahead decides the title |
| `JustWon` | The talker's team has just beaten the other one |
| `JustSwept` | The same, in a match of more than one game in which the other team won none |
| `JustWonTitle` | The same, in the match that decided the title |

**A text without one of the last three is for before a match, and one with them is for after a win.** After a win, `TalkerWonLast`, `TalkerLostLast` and `BeforeFinal` are never true, and a run counts that win.

### Facts about a player

| Fact | When it is true |
|---|---|
| `Pentakill`, `QuadraKill` | The player got one |
| `Best`, `Worst` | The best player of the winning team, or the worst of the losing one |
| `NeverDied`, `DiedOften(6)` | The player died in no game of the match, or that many times in one |
| `GreatDay`, `BadDay` | The player's mark for the match was "excellent" or better, or "terrible" |
| `WonAlone` | The player had a great day in the losing team |
| `IsStar` | Before this match, the player was among the five with the best marks in the league this season, after at least three matches |
| `IsRookie`, `IsDebut` | It is the player's first season, or first match |
| `IsBack` | The player had retired, and returned |
| `OldTeam` | The player beat a team they used to play for |
| `CameIn` | The player replaced someone during the series, and the team won from then on |
| `WinnerTalked` | The player had [provoked](press.md#trash-talk) the other team, or someone in it, before this match, and won |
| `LoserTalked` | The same, and lost |
| `AnsweredBack` | A rival had provoked the player, or the whole team, before this match, and the player's team won |

All the player facts of one storyline are about the same player. Its texts call them `player`, whoever it is. With the last three, `target` is the other one of the two, and `said` the words that started it. When the words were about the whole team, `target` is the player in the same role.

### Facts to come

The game doesn't know these yet, and refuses a storyline with one of them. Each moves to its table above with the [change](#what-comes-when) that adds it.

| Fact | When it is true |
|---|---|
| `PerfectGame` | The losing team ended a game with no kills, towers or objectives |

### The storylines of the base world

| Storyline | Facts | Size |
|---|---|---|
| Nobody can beat them | `WinnerWon(6)` | Big |
| The unbeaten team falls | `LoserHadWon(6)` | Huge |
| The unbeaten team falls to one of the last | `LoserHadWon(6)`, `WinnerInLast(2)` | Huge, instead of the one above |
| The underdogs win | `Upset` | Big |
| A team wins the title | `Final` | Historic |
| The underdogs win the title | `Upset`, `Final` | Historic, instead of the one above |
| A team is out | `LoserOut` | Big |
| Good at home, lost abroad | `Abroad`, `LoserOut`, `LoserWasBestAtHome` | Huge, instead of "a team is out" |
| A small region beats a big one | `Abroad`, `WeakerRegionWon` | Huge |
| From 2–0 down | `LoserLed(2)` | Huge |
| One bad call | `BadCall`, `LoserLed(1)` | Big |
| Tilt on stage | `Tilt` | Big |
| The star had a terrible day | `IsStar`, `BadDay` | Big |
| The star did it again | `IsStar`, `GreatDay` | Small |
| Pentakill | `Pentakill` | Big |
| A rookie shines | `IsRookie`, `GreatDay` | Big |
| Great, but alone | `WonAlone` | Small |
| Beating the old team | `OldTeam`, `GreatDay` | Big |
| The comeback of a veteran | `IsBack`, `GreatDay` | Huge |
| The substitute changed the series | `CameIn` | Big |
| A win at last | `WinnerHadLost(5)` | Big |
| In free fall | `LoserLost(5)` | Big |
| They always lose to this team | `WinnerWonLast(4)` | Small |
| The champion is out | `LoserWasChampion`, `LoserOut` | Huge, instead of "a team is out" |
| A first title | `FirstTitle` | Historic, instead of "a team wins the title" |
| Champions again | `TitleAgain` | Historic, instead of "a team wins the title" |
| Second place, again | `LostFinals(2)` | Big |
| Into the playoffs at the last moment | `WinnerIn`, `LoserOut`, `Rivals` | Big, instead of "a team is out" |
| A game for the record books | `LeagueRecord` | Small |
| A comeback in gold | `Comeback(5000)` | Small |
| Revenge | `LoserWonLast` | Small |
| A new leader | `WinnerFirst` | Small |
| Always the same winner in the final | `Final`, `LostFinalsToWinner(3)` | Historic, instead of "a team wins the title" |
| The end of a long run | `LoserHadWonAgainst(3)` | Big, instead of "the underdogs win", "revenge" and "talked too soon" |
| Said it and did it | `WinnerTalked` | Big |
| Talked too soon | `LoserTalked` | Big |

### Storylines to come

They need the [facts to come](#facts-to-come).

| Storyline | Facts | Size |
|---|---|---|
| A perfect game | `PerfectGame` | Big |

### What comes when

- **From the results alone:** everything about the teams, and the sizes, runs and places.
- **With the record of a game:** the series, the games and the players.
- **With playoffs:** `Final`, `LoserOut`, `WinnerIn`, and what a result leads to in a bracket. CBLOKO has playoffs in its first weeks, so these come first.
- **With international events and next seasons:** the rest of what was at stake.
- **With a table that knows which places are safe:** into the playoffs at the last moment.
- **With [trash talk](press.md):** what was said.
- **With the match engine:** perfect games.
- **With transfers and retirement:** the old team, the debut and the return.

A package can already use every fact in the tables above. One that the game can't know yet is never true.

### Ownership

`domain` owns the facts about teams, series and what was at stake, and how a storyline is chosen. The genre owns the facts that come from inside a game.

## Moddable data

```ron
storylines: {
  "storyline:unbeaten_falls_to_last": (
    size: Huge,
    facts: [LoserHadWon(6), WinnerInLast(2)],
    before: ["storyline:unbeaten_falls"],
  ),
},
excerpts: {
  "excerpt:menos_unbeaten_falls_to_last_1": (
    portal: "portal:menos",
    part: Detail,
    storyline: "storyline:unbeaten_falls_to_last",
    text: {"pt-BR": "...", "en": "..."},
  ),
},
```

- `before` lists storylines that this one replaces when both fit.
- An excerpt is for a storyline, for a list of facts in `when`, or for any match.
- The game refuses a storyline without facts, with the same fact twice, or with facts that can't be true together, such as `Sweep` and `LastGame`.

## Screens

None of its own. The article page and the feed show them.

## Scenarios

### STRY-001: The unbeaten team falls to the last one

- **Given** a team with seven wins in a row, and one that is last in the table after six matches
- **When** the last one wins their match
- **Then** the title and the first paragraph after the result are about the unbeaten team losing to one of the last, and not about a common upset

### STRY-002: A run isn't news every week

- **Given** a team whose sixth win in a row led an article
- **When** it wins its seventh and its eighth
- **Then** neither article tells that storyline again, not even in a paragraph, and the ninth can

### STRY-003: From 2–0 down

- **Given** a best-of-five in which a team loses the first two games and wins the next three
- **When** the article appears
- **Then** it is about the comeback in the series

### STRY-004: A bad call needs a bad call

- **Given** a series that a team lost after leading, without a decision that turned a game
- **When** the article appears
- **Then** it never blames a call

### STRY-005: One player for one storyline

- **Given** a match in which the league's star had a normal day and a rookie had a terrible one
- **When** the article appears
- **Then** it isn't about the star having a terrible day

### STRY-006: A mod adds a storyline

- **Given** a package with a storyline of `LoserWonLast` and `Pentakill`, and excerpts for it
- **When** both facts are true for a match
- **Then** an article can be about it, without any change to the game

### STRY-007: Facts that can't be true together

- **Given** a storyline with `Sweep` and `LastGame`
- **When** the game reads the package
- **Then** the problem has the file, the line and both facts

### STRY-008: A title is the news

- **Given** a final that also ended the loser's seven wins in a row
- **When** the article appears
- **Then** its title is about the team that won the title, and the seven wins can have a paragraph

### STRY-009: Lost, but not out

- **Given** the first match of a bracket in which everyone can lose once
- **When** it ends, before anyone knows who the winner plays next
- **Then** the news can say that the winner waits for its opponent, and that the loser is out if it loses again

### STRY-010: Always the same winner

- **Given** a team that lost its last two finals to the same opponent, and meets it in another one
- **When** the opponent wins again
- **Then** the article is about the third final in a row that it lost to this team

## Open questions

None.
