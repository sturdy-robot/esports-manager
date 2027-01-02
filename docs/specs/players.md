<!--
SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Players

- **Prefix:** `PLYR`
- **Status:** Accepted

## Summary

What a player is good at, who they are, how they feel today, and how that changes over a career. People are what this game does best, so most other specs read from this one.

## Rules

### Who they are

- A player has a nickname, and can have a full name. The player's page shows the full name in small text under the nickname, and every other page shows only the nickname.
- A player has an age, a nationality and the languages they speak, each with a level.
- People refer to a player as She, He or They. This only changes words. It never changes skills, money or who can play where, and every team is open to everyone.
- "They" is for people who chose it, and for a player whose package doesn't say. [ADR 0006](../adr/0006-i18n.md) says how each language writes it.
- **A country shows its flag and its name,** also in lists. The name is in the user's language.
- England, Scotland, Wales and Northern Ireland are in the list instead of the United Kingdom. Searching for the United Kingdom finds all four.
- The list has places that have their own ISO code and people who live there, such as Puerto Rico, and Kosovo.
- A package can give a player a picture. Without one, or if its file is damaged, the game shows a silhouette.
- **Value** is what other teams would probably pay. It is an estimate, like potential, and follows OVR, potential, age, contract length and fans.

### Skills

- Skills go from 1 to 99. There are two groups: general skills, which every genre uses, and genre skills.
- **General:** mentality, focus, tilt resistance and communication.
- Mentality is playing well under pressure. Tilt resistance is recovering after mistakes.
- **MOBA:** laning, farming, reflexes, accuracy, kiting, positioning, improvisation, support, objective control and game sense.
- "Mechanics" is the name of the group that holds reflexes, accuracy and kiting. It isn't a skill.
- Shotcalling isn't a skill either. It comes from communication and game sense.
- OVR is an average of skills, weighted by role.

### Traits

- A trait is a special quality that isn't a skill. A player has up to three.
- A player starts with some traits and earns others through what happens in their career. A high skill never gives a trait.
- A trait can be bad for the player.
- Examples:
  - **Quick Learner** gains champion experience twice as fast.
  - **Captain** makes the player's shotcalling more effective.
  - **Killer Instinct** makes the player more likely to get kills.

### Personality

- Every person has six personality values: ambition, loyalty, temper, work ethic, ego and sociability.
- They don't count towards OVR.
- The user never sees the numbers. They see descriptions such as "hot-headed" or "team player", and learn them by working with the person.
- A package can set a person's values. For everyone else, each new career draws them by chance, so the same player can be someone else in another career. Most values are near the middle, and few are extreme.
- Each talk with a player teaches the user one description, the strongest first. A value between 31 and 69 has none.

  | Value | 70 or more | 30 or less |
  |---|---|---|
  | Ambition | Ambitious | Easy-going |
  | Loyalty | Loyal | Restless |
  | Temper | Hot-headed | Calm |
  | Work ethic | Hard-working | Laid-back |
  | Ego | Proud | Modest |
  | Sociability | Team player | Reserved |

### Relationships and synergy

- A player has a relationship with each teammate and with the user. Friction hurts teamwork.
- Sharing a language helps two players build synergy.
- **Trust in the user** goes from 0 to 100 and starts at 50. The user sees it in words. The coach's [background](new-game.md#backgrounds) can move the start by 10.
- On the first day of each month, trust moves one point towards 50. So the background's effect fades during the first season.
- Trust in the user follows the user to their next job.
- Champions in a draft have synergy with each other too. The draft spec will define it.

### Condition

- **Stamina** affects how the player performs, and rest restores it.
- **Free solo queue** restores a little stamina and morale, and gives a little practice.
- **Assigned champion practice** in solo queue costs stamina, but less than a scrim, and earns experience with that champion.
- **Morale** is how the player feels about the team and their situation. It goes from 0 to 100 and starts at 50. The user sees five steps of 20 points: very low, low, okay, high and very high.
- A result changes the morale of every player in both teams. A win that was likely changes little, and a surprise changes a lot. Between equal teams it is about 8 points up or down, and at most about 15.
- **Nobody reacts exactly the same.** Each change to a player's morale or trust from a result or a talk is up to a quarter bigger or smaller, drawn for each player.
- Each day, morale moves one point towards 50.
- **Each step above or below okay adds or takes 1 OVR point** in a match. The OVR that the user sees stays the same.
- **Burnout** builds over weeks of low stamina. It takes far longer to recover from, and can force a break.
- **Form** rises with good recent matches. It drops when the player sits out or performs badly, for example after a bad matchup or in a team with bad synergy.

### Performance

- After each match, each player who took part gets one of six marks: terrible, bad, good, awesome, excellent or perfect.
- The mark compares what the player did with what their role is expected to do. A player can do well in a lost match.
- "Perfect" is rare. The limits between marks are package data, tuned with the measuring tool.
- Form follows the average mark of the last five matches. Terrible is cold, bad is poor, good is steady, awesome is good, and excellent or perfect is hot. Before their first match, a player has no form.

### Champions and roles

- Each player has a champion pool based on their role. The user can choose which champion a player practises.
- Playing a champion earns experience with it. Experience is divided into tiers, and each tier is harder to reach than the one before.
- Champions have an OVR too. The player's tier with a champion boosts that champion's OVR:

  | Tier | Boost |
  |---|---|
  | Novice | 0% |
  | Practiced | 4% |
  | Proficient | 9% |
  | Expert | 15% |
  | Master | 22% |
  | Signature | 30% |

- Most players reach Signature with one to three champions.
- A player learns a champion faster when it is similar to ones they already know.
- Experience fades slowly when a champion goes unplayed. A player drops a tier only once they are clearly below its limit, so a tier doesn't flicker.

- **Combined OVR** is the player's OVR plus the boosted champion OVR. Nothing caps the boost or the sum.
- A match calculation starts from the combined OVR and adds the individual skills that matter for it. A lane fight adds laning, for example. How much each skill adds is package data, tuned with the measuring tool in the [finance spec](finance.md).
- Each tier needs twice the experience of the one before.
- An unfamiliar champion has no penalty. It stays at Novice.
- Moving a player to another role works, but they perform worse until they learn it.

### What the user knows

- The user sees exact skills for their own players, and ranges for everyone else. Scouting and matches narrow the ranges.
- **A range starts five points wide,** such as 79–83. The real number can be any of the five, so the middle gives nothing away.
- A player's number always has the same place in its range, so looking again reveals nothing. Ranges stay between 1 and 99.
- **A team's OVR** is the average of its starters, rounded. For another team it is a range too.
- Potential is always an estimate, even for the user's own players.
- Morale, trust and talks are only on the pages of the user's own players. The matches and the form of every player are public.
- **The player's page says how much each skill counts** in their role: a lot, some, a little or not at all. It compares the skill's weight with the highest weight of that role, in thirds.
- The best skills on the page follow the numbers that the user sees, so their order says nothing more about a range.

### Careers

- Players debut in their late teens, mostly peak in their early twenties and retire around thirty.
- Fast physical skills fade first. Reading the game keeps improving.
- Some retired players return as coaches, analysts or streamers, and remember how the user treated them.

### Ownership

`domain` owns general skills, personality, relationships, condition and careers. They work the same for a 1v1 RTS, where a player's relationships are with practice partners, and a 5v5 FPS. `moba` owns MOBA skills, roles and champion pools.

## Moddable data

- Packages define the champion tiers, with their names, limits and boosts.
- Packages define players, their nationality, languages and optional picture, their starting traits and champion pools, and the weight of each skill in each role's OVR.
- Packages can add traits, built from a fixed list of effects.
- The base package's players are inspired by real ones, enough for a fan to recognise them. Skills follow how the real player plays. Personality is generated, so the game makes no claim about a real person.

## Screens

The [design language](../design/README.md#pictures) has the pictures of the Squad screen and the player page. The **Posts** tab shows what the player wrote, as the [community spec](community.md#social) says.

## Scenarios

### PLYR-001: Personality doesn't change OVR

- **Given** two players with the same role and skills, and different personalities
- **When** the game shows their OVR
- **Then** both have the same OVR

### PLYR-002: Personality numbers stay hidden

- **Given** any player, on the user's team or not
- **When** the user opens their profile
- **Then** it shows descriptions of their personality, and no number for it

### PLYR-003: Other teams' skills are ranges

- **Given** a player on another team
- **When** the user opens their profile
- **Then** each skill is a range, and their potential is an estimate

### PLYR-010: The middle of a range says nothing

- **Given** many players on other teams, all with an OVR of 81
- **When** the user looks at each of them, more than once
- **Then** each range is five wide and has 81, some start at 77 and some at 81, and a player's range never changes

### PLYR-004: Champion experience boosts the champion

- **Given** a player with an OVR of 70, and a champion with an OVR of 85
- **When** the player's tier with that champion is Signature
- **Then** the boosted champion OVR is 110.5, and the combined OVR is 180.5

### PLYR-005: The boost has no cap

- **Given** a player with an OVR of 99, and a champion with an OVR of 99
- **When** the player's tier with that champion is Signature
- **Then** the combined OVR is 227.7

### PLYR-006: A high skill doesn't give a trait

- **Given** a player with no traits
- **When** training raises one of their skills to 99
- **Then** they still have no traits

### PLYR-007: Skills still matter when the combined OVR is equal

- **Given** two players with the same combined OVR and the same other skills, one with higher laning
- **When** the game calculates a lane fight for each
- **Then** the player with higher laning has the higher value

### PLYR-008: A good match in a defeat

- **Given** a team that lost a match, and one of its players who did far more than their role is expected to
- **When** the user opens that player's matches
- **Then** the match shows as lost, and the player's mark is at least "awesome"

### PLYR-009: A player without a picture

- **Given** a package whose player has no picture
- **When** the user opens the squad
- **Then** the player has a silhouette, and the package loads without a warning

### PLYR-013: A player with a picture

- **Given** a package whose player has a picture
- **When** the user looks at the player's team in New Game, or opens the squad
- **Then** the picture is beside the player's name

### PLYR-015: Personality is different in each career

- **Given** a player whose package says nothing about their personality
- **When** two careers start with different seeds
- **Then** the player has other values in each, and the same seed gives the same values again

### PLYR-016: A mod sets a personality

- **Given** a player whose package sets their personality
- **When** a career starts
- **Then** the player has those values

### PLYR-017: A surprise moves morale more

- **Given** a strong team and a weak team, all with morale at 50
- **When** the weak team wins
- **Then** its players gain more morale than the strong team's would have for a win, and the strong team's lose about as much

### PLYR-018: Morale returns to okay

- **Given** a player with morale at 58, and no match or talk ahead
- **When** eight days pass
- **Then** their morale is 50, and it stays there

### PLYR-019: Morale counts in a match

- **Given** two teams with the same OVR, one where every player has very high morale and one where every player has very low morale
- **When** they play many games
- **Then** the first team wins about 62% of them, and the morale of a single player changes the odds too

### PLYR-014: A player's full name

- **Given** a package where one player has a full name and another has none
- **When** the user opens each player's page
- **Then** the first shows the full name under the nickname, and the second shows only the nickname

### PLYR-012: The nations of the United Kingdom

- **Given** a new coach
- **When** the user looks for "United Kingdom" in the nationalities
- **Then** they find England, Scotland, Wales and Northern Ireland, each with its own flag

## Open questions

None. The [practice spec](practice.md) defines how skills grow.
