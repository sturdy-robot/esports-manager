// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { MatchDayView, MatchView, StageView, TournamentPage } from "../../bindings";
import { lastDay, matchesOn } from "../../lib/bracket";

interface DaysToShow {
  /** The first day that still has matches to play. */
  readonly next: MatchDayView | undefined;
  /** The last day that is over. */
  readonly last: MatchDayView | undefined;
}

const isOver = (day: MatchDayView) => day.matches.every((match) => Boolean(match.score));

/** The match days that belong beside the table. */
export function daysToShow(days: readonly MatchDayView[]): DaysToShow {
  return {
    next: days.find((day) => !isOver(day)),
    last: days.findLast(isOver),
  };
}

/** The stage in progress, or the last one before it that has a table. */
export function lastTable({ stages, stage }: TournamentPage): StageView | undefined {
  const now = stages.findIndex(({ key }) => key === stage);
  return stages.slice(0, now + 1).findLast(({ round_robin }) => round_robin?.days.length);
}

interface DayOfBracket {
  /** What people call the stage. */
  readonly stage: string;
  readonly day: string;
  readonly matches: readonly MatchView[];
}

/** What a play-in or the playoffs play on one day, or on the last day with a result. */
export function bracketDay({ stages }: TournamentPage, wanted?: string): DayOfBracket | undefined {
  return stages
    .flatMap(({ name: stage, bracket }) => {
      const all = bracket?.matches ?? [];
      const day = wanted ?? lastDay(all);
      const matches = day ? matchesOn(all, day) : [];
      return day && matches.length > 0 ? [{ stage, day, matches }] : [];
    })
    .at(-1);
}
