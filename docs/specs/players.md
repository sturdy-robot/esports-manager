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
- **MOBA:** mechanics, laning, farming, reflexes, accuracy, map awareness, kiting, positioning, improvisation, support and objective control.
- OVR is an average of skills, weighted by role. It is for display. The match reads the skills themselves.

### Traits

- A trait is a special quality that isn't a skill. Examples:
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
- **Morale** is how the player feels about the team and their situation.
- **Burnout** builds over weeks of low stamina. It takes far longer to recover from, and can force a break.
- **Form** rises as the player plays matches.

### Champions and roles

- Each player has a champion pool based on their role.
- Playing a champion earns experience with it. Experience is divided into tiers, and each tier is harder to reach than the one before.
- A higher tier boosts the player in games on that champion, by up to 30% at the top tier.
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

- Packages define players, their starting champion pools and the weight of each skill in each role's OVR.
- The base package's players are inspired by real ones, enough for a fan to recognise them.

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

## Open questions

1. **Which skills overlap?** Mechanics covers reflexes, accuracy and kiting. Every skill needs its own effect in a match. Recommended: drop mechanics and show it as the name of that group.
2. **How does a player get a trait?** Recommended: some are there from the start, and others are earned through what happens in the career.
3. **How do the champion tiers work?** Recommended: six tiers, with only a few champions per player reaching the top one.
4. **What does solo queue do to stamina, and what is form exactly?** Recommended: free solo queue restores a little, assigned practice costs stamina. Form combines how much and how well a player has played recently.
5. **How are players based on real ones written?** Recommended: skills reflect how the real player plays, and personality is generated.
