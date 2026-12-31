// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { FluentDateTime } from "@fluent/bundle";

/**
 * A day in the game, such as `2027-02-10`, for a message. A game day has no
 * time zone (ADR 0012), so the computer's own must not move it.
 */
export function gameDay(day: string): FluentDateTime {
  return new FluentDateTime(new Date(day), { timeZone: "UTC" });
}
