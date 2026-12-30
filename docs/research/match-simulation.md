<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# Match simulation research

Collected on 2026-12-30, before the match spec. This is background, not a decision.

## How real matches behave

| Measure | Value | Where from |
|---|---|---|
| Average game length | 33:40 (Worlds 2026), 33:36 (LEC 2026), 32:25 (LPL 2026, 674 games) | [1], [2], [3] |
| Blue side wins | 57.1% of 98 games (Worlds 2026) | [1] |
| Team that takes a Baron wins | about 80% (Worlds 2026 and LEC Summer 2026) | [1], [4] |
| Kills per game | about 28 (LEC Summer 2026). The page doesn't say if that is both teams together | [4] |
| How often the state of the game predicts the winner | 55.8% in the first 4 minutes, up to 84.8% at 24 to 28 minutes, less after that | [5], ranked games |
| Winner predicted from champion experience and win rate alone, before the game | 75.1% | [6], ranked games up to Diamond |

Only [3], [5] and [6] were read in full. The numbers from [1], [2] and [4] come from search extracts, because those sites refuse automated reading. Check them before using them as limits. We found no good source yet for first dragon, first tower, or win rate by gold lead at 15 minutes.

Ranked games aren't professional games. Use [5] and [6] for the shape, not the exact numbers.

## Draft rules in 2026

- **Fearless Draft:** a champion picked in one game of a series can't be picked again by either team in that series.
- **First Selection:** the team that used to choose its side now chooses either the side or the draft position. The other team gets the choice that remains [7].

A best-of-five under Fearless needs at least 60 champions: 40 locked from four games, 10 bans and 10 picks. It needs more in practice, because every role must still have choices.

## What we learn from the Python engine

It is at the tag `python-final`, in `esm/models/moba/`. Every step picks one event at random (nothing, fight, jungle, tower, inhibitor or nexus), then picks who wins it.

- **Skill hardly matters.** A team's chance to win an event is its share of both teams' total score. The totals are large, so the share stays near half. A team that is 20 combined OVR points better in every role starts with only a 53% chance per event.
- **Objectives are close to a coin flip.** The chance to steal one is also a share of two large totals, so it is about 50%.
- **Individual players don't matter in a fight.** The killer and the victim are picked at random.
- **A result has no cause.** The commentary can say what happened, but not why.

The lesson is to compare teams by the difference between them, not by their share of a total.

## Other work

Riot's own win probability model uses game time, share of gold, experience, players alive, towers, dragons, and the timers for inhibitors, Baron and Elder [8]. We found no published simulator of a whole match.

## Sources

1. https://loltv.gg/event/worlds-2026/stats
2. https://rft.gg/event/lec-2026/stats
3. https://outdrafted.lol/q/average-game-length-lpl
4. https://loltv.gg/event/lec-summer-2026/stats
5. Jalovaara, "Win probability estimation for strategic decision-making in esports", 2024: https://sal.aalto.fi/publications/pdf-files/theses/mas/tjal24a_public.pdf
6. Do et al., 2021: https://ar5iv.labs.arxiv.org/html/2108.02799
7. https://lolesports.com/en-AU/news/season-start-2026-lol-esports
8. https://lolesports.com/en-US/news/dev-diary-win-probability-powered-by-aws-at-worlds
