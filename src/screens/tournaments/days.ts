// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { MatchDayView } from "../../bindings";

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
