<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Players

- **Prefix:** `PLYR`
- **Status:** Draft

## Summary

What a player is good at, who they are, how they feel today, and how that changes over a career. People are what this game does best, so most other specs read from this one.

## Rules

### Skills

- Skills go from 1 to 99. There are two groups: general skills, which every genre uses, and genre skills.
- **General:** mentality, focus, tilt resistance and communication.
- Mentality is playing well under pressure. Tilt resistance is recovering after mistakes.
- **MOBA:** laning, farming, reflexes, accuracy, kiting, positioning, improvisation, support, objective control and game sense.
- "Mechanics" is the name of the group that holds reflexes, accuracy and kiting. It isn't a skill.
- Shotcalling isn't a skill either. It comes from communication and game sense.
- OVR is an average of skills, weighted by role. It is for display. The match reads the skills themselves.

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

### Relationships and synergy

- A player has a relationship with each teammate and with the user. Friction hurts teamwork.
- Sharing a language helps two players build synergy.
- Trust in the user follows the user to their next job.
- Champions in a draft have synergy with each other too. The draft spec will define it.

### Condition

- **Stamina** affects how the player performs, and rest restores it.
- **Free solo queue** restores a little stamina and morale, and gives a little practice.
- **Assigned champion practice** in solo queue costs stamina, but less than a scrim, and earns experience with that champion.
- **Morale** is how the player feels about the team and their situation.
- **Burnout** builds over weeks of low stamina. It takes far longer to recover from, and can force a break.
- **Form** rises with good recent matches. It drops when the player sits out or performs badly, for example after a bad matchup or in a team with bad synergy.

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
- An unfamiliar champion has no penalty. It stays at Novice.
- Moving a player to another role works, but they perform worse until they learn it.

### What the user knows

- The user sees exact skills for their own players, and ranges for everyone else. Scouting and matches narrow the ranges.
- Potential is always an estimate, even for the user's own players.

### Careers

- Players debut in their late teens, mostly peak in their early twenties and retire around thirty.
- Fast physical skills fade first. Reading the game keeps improving.
- Some retired players return as coaches, analysts or streamers, and remember how the user treated them.

### Ownership

`domain` owns general skills, personality, relationships, condition and careers. They work the same for a 1v1 RTS, where a player's relationships are with practice partners, and a 5v5 FPS. `moba` owns MOBA skills, roles and champion pools.

## Moddable data

- Packages define the champion tiers, with their names, limits and boosts.
- Packages define players, their starting traits and champion pools, and the weight of each skill in each role's OVR.
- Packages can add traits, built from a fixed list of effects.
- The base package's players are inspired by real ones, enough for a fan to recognise them. Skills follow how the real player plays. Personality is generated, so the game makes no claim about a real person.

## Screens

None yet. Mockups follow once the design sessions end.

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

## Open questions

1. **Are these the right tiers and boosts?** The tier names and the rule that tiers only ever help come from the October 2026 Rust version, which had no numbers. The top boost of 30% is the maintainer's. The steps in between are a proposal. Recommended: keep them, and make each tier need twice the experience of the one before. All of it is package data, tuned once matches run.
2. **How does a match use the combined OVR?** Recommended: the same sum, one skill at a time. A lane fight adds the player's laning to the champion's boosted strength in lane. The combined OVR is the summary the user sees.
