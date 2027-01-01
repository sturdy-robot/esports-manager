// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "vitest";
import type { MatchDayView } from "../../bindings";
import { daysToShow } from "./days";

const day = (number: number, ...scores: readonly ([number, number] | null)[]): MatchDayView => ({
  number,
  day: "2027-01-16",
  matches: scores.map((score) => ({ first: "team:a", second: "team:b", hour: 13, score })),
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
