// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { describe, expect, it } from "vitest";
import { playoffs } from "../test/bracket";
import { draw, lastDay, letterOf, matchesOn } from "./bracket";

const matches = playoffs({ today: "2027-02-21", isPlayed: false });
const drawing = draw(matches, 90) ?? expect.fail();
const spot = (index: number) => drawing.spots[index] ?? expect.fail();

describe("a drawn bracket", () => {
  it("has each match halfway between those before it", () => {
    const [one, two, three, four] = [0, 1, 2, 3].map(spot);
    expect(three?.top).toBe(one?.top);
    expect(four?.top).toBe(two?.top);
    expect(spot(5).top).toBe(((one?.top ?? 0) + (two?.top ?? 0)) / 2);
  });

  it("has the last match between both parts", () => {
    const [upper, lower, last] = [5, 8, 9].map((index) => spot(index).top);
    expect(last).toBe(((upper ?? 0) + (lower ?? 0)) / 2);
    expect(lower).toBeGreaterThan(upper ?? Number.POSITIVE_INFINITY);
  });

  it("puts the rounds beside each other, without overlaps", () => {
    const places = drawing.spots.map(({ start, top }) => `${start} ${top}`);
    expect(new Set(places).size).toBe(matches.length);
    expect(drawing.width).toBe(6 * 12 - 1.25);
    expect(Math.max(...drawing.spots.map(({ top }) => top))).toBeLessThan(drawing.height);
  });

  it("names both parts, and only when there are two", () => {
    expect(drawing.parts.map(({ part }) => part)).toEqual(["upper", "lower"]);
    const upper = matches.filter(({ part }) => part === "upper");
    expect(draw(upper, 90)?.parts).toEqual([]);
  });

  it("has a line for each winner that plays on", () => {
    // Two go to the semifinals, and so on. Losers have no line.
    expect(drawing.lines).toHaveLength(9);
    expect(drawing.lines[0]).toMatch(/^M10.75 [\d.]+H11.375V[\d.]+H12$/);
  });
});

it("gets narrower in a smaller window, until it doesn't fit", () => {
  expect(draw(matches, 64)).toMatchObject({ width: 64, column: 65.25 / 6 - 1.25 });
  expect(draw(matches, 61.75)?.column).toBe(9.25);
  expect(draw(matches, 61.7)).toBeUndefined();
  expect(draw(matches.slice(0, 2), 9.25)?.column).toBe(9.25);
});

it("has a letter for each match with the same name", () => {
  const letters = matches.map((_, index) => letterOf(matches, index));
  expect(letters.slice(0, 4)).toEqual(["A", "B", "A", "B"]);
  expect(letters.slice(4)).toEqual([...Array(6)].map(() => undefined));
  const first = matches[0] ?? expect.fail();
  const many = [...Array(32)].map(() => ({ ...first }));
  const all = many.map((_, index) => letterOf(many, index));
  expect([all[25], all[26], all[31]]).toEqual(["Z", "AA", "AF"]);
  expect(new Set(all).size).toBe(32);
  expect(letterOf(matches, 99)).toBeUndefined();
});

it("gives the matches of a day whose teams are known", () => {
  expect(matchesOn(matches, "2027-02-20")).toHaveLength(3);
  expect(matchesOn(matches, "2027-02-28")).toEqual([]);
});

it("knows the last day with a result", () => {
  expect(lastDay(matches)).toBe("2027-02-20");
  expect(lastDay([])).toBeUndefined();
});
