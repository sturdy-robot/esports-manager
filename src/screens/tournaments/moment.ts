// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactLocalization } from "@fluent/react";
import type { Moment } from "../../bindings";
import { gameDay } from "../../lib/dates";

/** What happens in a tournament today, in a few words. */
export function momentText(l10n: ReactLocalization, now: Moment): string {
  switch (now.kind) {
    case "starts":
      return l10n.getString("tournament-starts", { day: gameDay(now.day) });
    case "match_day":
      return l10n.getString("match-day-today", { number: now.number });
    case "stage":
      return now.name;
    case "over":
      return l10n.getString("tournament-over");
  }
}
