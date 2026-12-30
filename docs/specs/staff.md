<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Staff

- **Prefix:** `STAF`
- **Status:** Accepted

## Summary

The people who work for the user. They do the jobs the user can't, and how well they do them matters.

## Rules

| Job | What they do |
|---|---|
| Assistant coach | Does delegated tasks, suggests picks in the draft |
| Analyst | Makes opponent review teach more |
| Skills coach | Makes players' skills grow faster |
| Scout | Reveals skills and personality, for the ladder and transfers |
| Psychologist | Helps morale and recovery from burnout |

- When a job is empty, its work is done badly or not at all. With no assistant coach, the user can't delegate.
- Staff are people like players. They have skills for their job, a personality, a contract and trust in the user.
- Other teams can hire them away, by the same rules as players.
- Some retired players become staff.
- AI teams hire, fire and use staff by the same rules.

### Ownership

`domain` owns staff. The jobs are the same in every genre.

## Moddable data

Packages define staff, and how much each job's skill changes its result.

## Screens

None yet. Mockups follow once the design sessions end.

## Scenarios

### STAF-001: No assistant, no delegation

- **Given** a team with no assistant coach
- **When** the user looks at a task they could delegate
- **Then** the button is disabled, and says that the team needs an assistant coach

### STAF-002: A better skills coach grows players faster

- **Given** two identical teams with the same plan, one with a better skills coach
- **When** a split passes
- **Then** that team's players have grown more

## Open questions

None.
