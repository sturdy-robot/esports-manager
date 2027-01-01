// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { readFileSync } from "node:fs";
import { describe, expect, test } from "vitest";
import { contrast } from "../lib/contrast";

const css = readFileSync(new URL("./tokens.css", import.meta.url), "utf8");
const TOKEN = /(--[\w-]+):\s*light-dark\((#[0-9a-f]{6}), (#[0-9a-f]{6})\);/g;
const tokens = [...css.matchAll(TOKEN)].map(([, name, light, dark]) => ({
  name: String(name),
  light: String(light),
  dark: String(dark),
}));

/** Text or a fill, and the one colour it sits on. */
const FIXED_PAIRS = [
  ["--on-action", "--action", 4.5],
  ["--on-action", "--action-hover", 4.5],
  ["--on-action", "--action-pressed", 4.5],
  ["--on-danger", "--danger", 4.5],
  ["--on-morale", "--morale-very-high", 4.5],
  ["--on-morale", "--morale-high", 4.5],
  ["--on-morale", "--morale-okay", 4.5],
  ["--on-morale", "--morale-low", 4.5],
  ["--on-morale", "--morale-very-low", 4.5],
  ["--on-result", "--result-won", 4.5],
  ["--on-result", "--result-drawn", 4.5],
  ["--on-result", "--result-lost", 4.5],
  ["--surface-base", "--meter-fill", 3],
  ["--meter-fill", "--meter-track", 3],
  ["--on-scene", "--scene-base", 7],
  ["--photo-line", "--photo-edge", 3],
  ["--photo-focus", "--photo-edge", 3],
] as const;

test("black on white has the highest contrast", () => {
  expect(contrast("#000000", "#ffffff")).toBeCloseTo(21);
});

test("every colour was read", () => {
  expect(tokens.length).toBeGreaterThan(0);
  expect(tokens).toHaveLength([...css.matchAll(/^\s*--/gm)].length);
});

describe.each(["light", "dark"] as const)("in the %s theme", (theme) => {
  const colour = (name: string) => {
    const token = tokens.find((each) => each.name === name);
    if (!token) {
      throw new Error(`tokens.css has no ${name}`);
    }
    return token[theme];
  };
  const names = (prefix: string) =>
    tokens.map((token) => token.name).filter((name) => name.startsWith(prefix));
  const onEverySurface = (prefix: string) =>
    names(prefix).flatMap((front) => names("--surface-").map((back) => [front, back] as const));

  // WCAG 2.2 AA, criterion 1.4.3.
  test.each(onEverySurface("--text-"))("%s is readable on %s", (front, back) => {
    expect(contrast(colour(front), colour(back))).toBeGreaterThanOrEqual(4.5);
  });

  // WCAG 2.2 AA, criterion 1.4.11.
  test.each([...onEverySurface("--focus-"), ...onEverySurface("--border-")])(
    "%s is visible on %s",
    (front, back) => {
      expect(contrast(colour(front), colour(back))).toBeGreaterThanOrEqual(3);
    },
  );

  test.each(FIXED_PAIRS)("%s stands out on %s", (front, back, least) => {
    expect(contrast(colour(front), colour(back))).toBeGreaterThanOrEqual(least);
  });
});
