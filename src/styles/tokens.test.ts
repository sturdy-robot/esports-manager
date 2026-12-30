// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { contrast } from "../lib/contrast";

const css = readFileSync(new URL("./tokens.css", import.meta.url), "utf8");
const tokens = [...css.matchAll(/(--[\w-]+):\s*(#[0-9a-f]{6});/g)].map(([, name, colour]) => ({
  name: String(name),
  colour: String(colour),
}));
const named = (prefix: string) => tokens.filter((token) => token.name.startsWith(prefix));

function pairs(prefix: string) {
  return named(prefix).flatMap((front) =>
    named("--surface-").map((back) => [front.name, back.name, front.colour, back.colour] as const),
  );
}

test("black on white has the highest contrast", () => {
  expect(contrast("#000000", "#ffffff")).toBeCloseTo(21);
});

test("every colour was read", () => {
  expect(tokens).toHaveLength([...css.matchAll(/^\s*--/gm)].length);
});

// WCAG 2.2 AA, criterion 1.4.3.
test.each(pairs("--text-"))("%s is readable on %s", (_front, _back, front, back) => {
  expect(contrast(front, back)).toBeGreaterThanOrEqual(4.5);
});

// WCAG 2.2 AA, criterion 1.4.11.
test.each([...pairs("--focus-"), ...pairs("--border-")])(
  "%s is visible on %s",
  (_front, _back, front, back) => {
    expect(contrast(front, back)).toBeGreaterThanOrEqual(3);
  },
);
