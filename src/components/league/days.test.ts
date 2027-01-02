// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "vitest";
import type { MatchDayView, StageView, TournamentPage } from "../../bindings";
import { daysToShow, lastTable } from "./days";

const day = (number: number, ...scores: readonly ([number, number] | null)[]): MatchDayView => ({
  number,
  day: "2027-01-16",
  matches: scores.map((score) => ({
    first: "team:a",
    second: "team:b",
    hour: 13,
    is_deciding: false,
    score,
  })),
});
const numbers = (days: readonly MatchDayView[]) => {
  const { next, last } = daysToShow(days);
  return [next?.number, last?.number];
};

test("a stage shows its next day and the last one that is over", () => {
  expect(numbers([day(1, [1, 0]), day(2, [0, 1]), day(3, null), day(4, null)])).toEqual([3, 2]);
});

test("a day with one match left is still the next one", () => {
  expect(numbers([day(1, [1, 0]), day(2, [0, 1], null)])).toEqual([2, 1]);
});

test("before and after a stage there is only one of them", () => {
  expect(numbers([day(1, null)])).toEqual([1, undefined]);
  expect(numbers([day(1, [1, 0])])).toEqual([undefined, 1]);
});

const stage = (key: string, days: readonly MatchDayView[] | null): StageView => ({
  key,
  name: key,
  starts: "2027-01-16",
  ends: "2027-01-30",
  every_team: true,
  round_robin: days && { best_of: 1, table: [], days: [...days] },
});

test("a page without a table yet shows the one before it", () => {
  const stages = [stage("group", [day(1, null)]), stage("play_in", []), stage("final", null)];
  const shown = (now: string, all = stages) =>
    lastTable({ stages: all, stage: now } as TournamentPage)?.key;
  expect(shown("group")).toBe("group");
  expect(shown("play_in")).toBe("group");
  expect(shown("final")).toBe("group");
  expect(shown("final", stages.slice(1))).toBeUndefined();
});
