// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "vitest";
import { countriesIn } from "./countries";

test("every country has a name, in the order of the language", () => {
  const english = countriesIn("en");
  expect(new Set(english.map(({ value }) => value)).size).toBe(249);
  expect(english.filter(({ value, label }) => value === label)).toEqual([]);
  expect(english[0]?.label).toBe("Afghanistan");
  const portuguese = countriesIn("pt-BR").map(({ label }) => label);
  expect(portuguese).toContain("Coreia do Sul");
  // Not after Zimbabwe, where the letter's number would put it.
  expect(portuguese.indexOf("África do Sul")).toBeLessThan(portuguese.indexOf("Brasil"));
});
