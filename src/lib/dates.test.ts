// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { afterEach, expect, test, vi } from "vitest";
import { gameDay, newsDay, pastTime } from "./dates";
import { messagesFor } from "./languages";

function shown(tag: string, day: string): string {
  const bundle = messagesFor(tag);
  const pattern = bundle.getMessage("career-today")?.value;
  return pattern ? bundle.formatPattern(pattern, { day: gameDay(day) }) : "";
}

afterEach(() => {
  vi.unstubAllEnvs();
});

test("a day stays the same west of Greenwich", () => {
  vi.stubEnv("TZ", "America/Sao_Paulo");
  expect(shown("en", "2027-02-10")).toBe("Wednesday 10 February");
  expect(shown("pt-BR", "2027-02-10")).toBe("quarta-feira, 10 de fevereiro");
});

test("a time on this computer says how long ago it was", () => {
  vi.stubEnv("TZ", "America/Sao_Paulo");
  const now = new Date("2027-01-01T12:00:00-03:00");
  const shownTime = (time: string) => {
    const bundle = messagesFor("en");
    const pattern = bundle.getMessage("save-made")?.value;
    const args = pastTime(Date.parse(time) / 1000, now);
    // Fluent marks where a text it fills in begins and ends.
    return pattern ? bundle.formatPattern(pattern, args).replace(/[\u2068\u2069]/g, "") : "";
  };
  expect(shownTime("2027-01-01T00:05:00-03:00")).toBe("Today, 00:05");
  // Already 1 January in Greenwich.
  expect(shownTime("2026-12-31T22:41:00-03:00")).toBe("Yesterday, 22:41");
  expect(shownTime("2026-12-30T22:41:00-03:00")).toBe("30 December 2026");
  expect(pastTime(Date.parse("2027-03-04T10:00:00Z") / 1000, now).day).toBe("year");
});

test("news says how long ago it came out", () => {
  vi.stubEnv("TZ", "America/Sao_Paulo");
  const when = (day: string) => newsDay(day, "2027-03-01").when;
  expect(when("2027-03-01")).toBe("today");
  expect(when("2027-02-28")).toBe("yesterday");
  expect(when("2027-02-27")).toBe("older");
});
