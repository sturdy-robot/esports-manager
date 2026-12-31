<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# New game and saving

- **Prefix:** `GAME`
- **Status:** Accepted

## Summary

How a career begins, and how the user keeps it. [ADR 0004](../adr/0004-sqlite-saves.md) defines the save file, and [ADR 0009](../adr/0009-portable-data-folder.md) says where it lives.

## Rules

### Main menu

- It has the full logo and the buttons, in the centre: Resume, New game, Load game, World Editor, [Settings](settings.md) and Quit.
- **Resume** opens the save that was made last, in any career.
- Before the first career there is no Resume, and Load game says that there are no saves.
- The bottom left has links to GitHub and Discord, and the [bug report](bug-report.md). Discord says "coming soon" until there is a server. The bottom right has the version.
- On Android and iOS there is no Quit.

### Starting

1. The user picks a world.
2. They create their coach: a picture, a name, how people refer to them, a nationality and a background. The base world has seven backgrounds: Analyst, Former assistant coach, Caster, Former pro, New face, Solo queue legend and Streamer.
3. They choose a team, or start unemployed. OVRs are ranges here, because the user hasn't worked with anyone yet.
4. They choose when to start:
   - **Start with the season** begins just before the first match, with the roster as it is. This is the default.
   - **Build the roster** begins when the transfer window opens.
   - The world sets both days, so an older season starts in its own year. In the base world they are 4 January 2027 and 16 November 2026.

### Backgrounds

- A background has a small plus and a small minus. New face has two minuses. The card shows both, so the user knows what they choose.
- The effects fade during the first season. They never change a match directly, and the [board's rules](board.md) for firing a coach stay the same.
- Players and the news sometimes mention the coach's background.

| Background | Plus | Minus |
|---|---|---|
| Analyst | Rival players' OVR ranges are 3 points wide, not 5 | Their players trust them a little less at first |
| Former assistant coach | Their first 1on1s go a little better | Fewer job offers at first |
| Caster | Team talks work a little better | Bad results get harsher news |
| Former pro | Their players trust them a little more at first | The board's mood drops faster after losses |
| New face | The board's mood drops more slowly after losses | Fewer job offers, and a little less trust at first |
| Solo queue legend | Solo queue players' OVR ranges are 3 points wide, not 5 | Players over 25 trust them a little less at first |
| Streamer | The team gains some fans when they join | Losing streaks cost more fans |

- **An effect that doesn't work yet says "coming soon" on the card.** The Analyst's plus works. The others wait for scouting, trust, talks, job offers, fans, news and the board.
- **A narrow range is always inside the wide one.** On its own, neither one says where in it the number is.

### How people refer to the coach

- The user chooses She, He or They. Nothing is chosen at first, and the picture doesn't change it.
- It only changes words, as [Players](players.md#who-they-are) says.

### The coach's picture

- The user picks one that comes with the game, or uses their own. The game comes with 20 drawn people, most of them in their twenties like most coaches, and 5 silhouettes.
- These pictures belong to the game, not to a package. A career keeps working when its packages are gone.
- Each picture has words that say what it shows, for people who can't see it.
- **Their own can be a PNG, JPEG or WebP file,** up to 20 MB and 50 megapixels. The game looks at what is in the file, not at its name. It refuses a picture with a side under 128 pixels, because it would look blurry.
- "Use my own" is above the pictures of the game, so it is easy to find on a phone.
- **The user chooses the square part to keep,** and sees it at two sizes while they do. It starts as the largest square in the middle, and has at least 128 pixels on each side. A photo from a phone stands the right way up.
- **The game shrinks it** to a JPEG of at most 512 × 512 pixels. It never enlarges a picture. If a side of the picture has fewer than 256 pixels, the dialog says that it can look blurry.
- Behind a transparent picture is the dark grey of the drawn coaches.
- After that, the user's picture is the first in the list. It stays there when they pick another one.
- The saved picture has no hidden data, such as where a photo was taken. The user's file doesn't change.

### Saving

- The game saves by itself every day, and keeps the last three of those saves.
- The user can save by hand at any time outside a match.
- A new save never replaces another file. If making one fails, nothing is left behind.

### Loading

- Saves are grouped by career. Each one says when it is in the game, when it was made, and if it was automatic.
- The user can rename, export and delete saves, and import one from another device.
- **A save opens without its world,** because New Game copied the world into it. The list says which world and version it came from, and whether that world is installed.
- Deleting asks first, and names what is lost.
- The game only opens its own saves. It refuses any other file, and a save from a newer version of the game, without changing them.
- **A damaged save never becomes a guess.** If a value can't be right, such as a skill of 0, the game says that it can't read the save, and the user can still use the rest of the game. The details name the value and whose it is, for a bug report.

### Ownership

`app` owns starting and saving.

## Moddable data

A world is one or more packages. It has the two start dates, the regions and the backgrounds of a coach. The [packages spec](packages.md) has the details.

## Screens

The [design language](../design/README.md#main-menu) has the pictures. In compact, careers are in a selector above the saves.

## Scenarios

### GAME-001: Starting unemployed

- **Given** a new coach
- **When** the user chooses to start without a team
- **Then** the world starts, and they can receive job offers

### GAME-004: Starting early opens the window

- **Given** a new game that starts with "build the roster"
- **When** the first day begins
- **Then** the transfer window is open, and the season's first match is in January

### GAME-002: Only three automatic saves remain

- **Given** a game with three automatic saves
- **When** another day passes
- **Then** the oldest one is replaced, and saves made by hand are untouched

### GAME-003: No saving during a match

- **Given** a match has started
- **When** the user tries to save
- **Then** the game says that they can save after the match

### GAME-005: A save needs no installed world

- **Given** a save whose world isn't installed any more
- **When** the user opens Load game
- **Then** the save names its world, says that it isn't installed, and can be loaded

### GAME-006: Resume opens the newest save

- **Given** two careers, each with several saves
- **When** the user presses Resume
- **Then** the save that was made last opens

### GAME-007: A new save replaces nothing

- **Given** a file with the name that a new save would get
- **When** the game makes the save
- **Then** it fails, and the file is as it was

### GAME-008: Half a save is no save

- **Given** a new save that can't be finished
- **When** it fails
- **Then** the folder has no new file

### GAME-009: A file of another program

- **Given** a text file, or a database of another program
- **When** the user opens it as a save
- **Then** the game says that it isn't a save, and the file is as it was

### GAME-010: A save from a newer version

- **Given** a save that a newer version of the game made
- **When** the user opens it
- **Then** the game says that another version made it

### GAME-011: A damaged career

- **Given** a career whose save has a player with a skill of 0
- **When** the game opens it
- **Then** the main menu says that the career couldn't be read, and the details name the player

### GAME-012: A large photo becomes a small picture

- **Given** a JPEG photo of 4000 × 3000 pixels that says where it was taken
- **When** the user picks it and chooses a square part of it
- **Then** the coach's picture is a JPEG of 512 × 512 pixels without the place, and the photo hasn't changed

### GAME-013: A small picture isn't enlarged

- **Given** a PNG picture of 200 × 200 pixels
- **When** the user picks it and keeps all of it
- **Then** the coach's picture is 200 × 200 pixels

### GAME-014: A picture that can't be used

- **Given** a text file called `me.png`, a file over 20 MB, a picture over 50 megapixels and one of 100 × 100 pixels
- **When** the user picks each of them
- **Then** the game says what is wrong with it, and the coach keeps the picture they had

### GAME-015: A career keeps how people refer to the coach

- **Given** a career whose coach is "She"
- **When** the user closes the game and resumes the career
- **Then** the coach is still "She"

### GAME-016: The game uses the coach's words

- **Given** a coach whose user chose "She", with the game in Brazilian Portuguese
- **When** the news writes about the coach
- **Then** it says "a técnica", and never "o técnico"

### GAME-017: An analyst knows more about other teams

- **Given** a new coach who chose Analyst
- **When** the user looks at the teams to choose from
- **Then** each OVR is a range of three numbers, inside the range of five that another coach sees

## Open questions

None.
