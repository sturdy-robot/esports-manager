// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { describe, expect, test } from "vitest";
import { firstPart, largestSide, moveBy, moveMiddle, pullCorner, resize, stepOf } from "./part";

const PHOTO = { width: 4000, height: 3000, least: 128 };
const PART = { left: 1000, top: 1000, side: 1000 };

test("the first part is the largest square in the middle", () => {
  expect(firstPart(PHOTO)).toEqual({ left: 500, top: 0, side: 3000 });
  expect(firstPart({ width: 301, height: 400, least: 128 })).toEqual({
    left: 0,
    top: 50,
    side: 301,
  });
  expect(largestSide(PHOTO)).toBe(3000);
});

describe("moving", () => {
  test("keeps the size", () => {
    expect(moveBy(PHOTO, PART, 10, -20)).toEqual({ left: 1010, top: 980, side: 1000 });
    expect(moveMiddle(PHOTO, PART, 2000.4, 1200)).toEqual({ left: 1500, top: 700, side: 1000 });
  });

  test("stops at every edge", () => {
    expect(moveBy(PHOTO, PART, -5000, -5000)).toEqual({ left: 0, top: 0, side: 1000 });
    expect(moveBy(PHOTO, PART, 5000, 5000)).toEqual({ left: 3000, top: 2000, side: 1000 });
    expect(moveMiddle(PHOTO, PART, 0, 2999)).toEqual({ left: 0, top: 2000, side: 1000 });
  });
});

describe("a new size", () => {
  test("keeps the middle", () => {
    expect(resize(PHOTO, PART, 500)).toEqual({ left: 1250, top: 1250, side: 500 });
  });

  test("moves the square when it would leave the photo", () => {
    expect(resize(PHOTO, { left: 0, top: 2000, side: 1000 }, 2000)).toEqual({
      left: 0,
      top: 1000,
      side: 2000,
    });
  });

  test("has a smallest and a largest", () => {
    expect(resize(PHOTO, PART, 1).side).toBe(128);
    expect(resize(PHOTO, PART, 9000)).toEqual({ left: 0, top: 0, side: 3000 });
  });
});

describe("pulling a corner", () => {
  const pull = (isRight: boolean, isBottom: boolean, x: number, y: number) =>
    pullCorner(PHOTO, PART, { isRight, isBottom }, x, y);

  test("keeps the opposite corner where it is", () => {
    expect(pull(true, true, 2500, 1200)).toEqual({ left: 1000, top: 1000, side: 1500 });
    expect(pull(false, false, 1500, 1700)).toEqual({ left: 1500, top: 1500, side: 500 });
    expect(pull(true, false, 2200, 900)).toEqual({ left: 1000, top: 800, side: 1200 });
    expect(pull(false, true, 900, 2300)).toEqual({ left: 700, top: 1000, side: 1300 });
  });

  test("stops at the edges and at the smallest size", () => {
    expect(pull(true, true, 9000, 9000)).toEqual({ left: 1000, top: 1000, side: 2000 });
    expect(pull(false, false, -9000, -9000)).toEqual({ left: 0, top: 0, side: 2000 });
    expect(pull(false, false, 3000, 3000)).toEqual({ left: 1872, top: 1872, side: 128 });
  });
});

test("a step is never nothing", () => {
  expect(stepOf(PHOTO)).toBe(75);
  expect(stepOf({ width: 10, height: 10, least: 1 })).toBe(1);
});
