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

/**
 * When something happened on this computer, for a message with `$day` and
 * `$when`. It is in the computer's own time zone, unlike a day in the game.
 */
export function pastTime(seconds: number, now = new Date()) {
  const when = new Date(seconds * 1000);
  const before = new Date(now);
  before.setDate(now.getDate() - 1);
  return { day: dayName(when, now, before), when: new FluentDateTime(when) };
}

function dayName(when: Date, now: Date, before: Date): "today" | "yesterday" | "year" | "older" {
  switch (when.toDateString()) {
    case now.toDateString():
      return "today";
    case before.toDateString():
      return "yesterday";
    default:
      return when.getFullYear() === now.getFullYear() ? "year" : "older";
  }
}

/** How a game day looks from today, for a message with `$when` and `$day`. */
export function newsDay(day: string, today: string) {
  const days = (new Date(today).getTime() - new Date(day).getTime()) / 86_400_000;
  const when = days === 0 ? "today" : days === 1 ? "yesterday" : "older";
  return { when, day: gameDay(day) };
}

/** The first and the last day of something, for a message with `$first` and `$last`. */
export function dayRange({ starts, ends }: { readonly starts: string; readonly ends: string }) {
  return { first: gameDay(starts), last: gameDay(ends) };
}
