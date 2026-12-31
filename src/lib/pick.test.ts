// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "vitest";
import { pickFor } from "./pick";

const HAIR = ["short", "long", "spiky"] as const;

test("the same id always gets the same one", () => {
  expect(pickFor("player:pavio", HAIR)).toBe(pickFor("player:pavio", HAIR));
});

test("different ids share out every one", () => {
  const ids = Array.from({ length: 50 }, (_, index) => `player:p${index}`);
  expect(new Set(ids.map((id) => pickFor(id, HAIR)))).toEqual(new Set(HAIR));
});

test("the order of the letters matters", () => {
  const picked = ["ab", "ba", "aab", "aba", "baa"].map((id) => pickFor(id, HAIR));
  expect(new Set(picked).size).toBeGreaterThan(1);
});
