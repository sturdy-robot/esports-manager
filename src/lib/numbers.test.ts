// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "vitest";
import { readWholeNumber } from "./numbers";

test.each([
  ["12000", "en", 12_000],
  ["12,000", "en", 12_000],
  ["1,234,567", "en", 1_234_567],
  ["12.000", "pt-BR", 12_000],
  ["12 000", "fr", 12_000],
  ["1,00,000", "hi", 100_000],
  ["  7 ", "en", 7],
  ["0", "en", 0],
])("%s in %s is %i", (text, language, number) => {
  expect(readWholeNumber(text, language)).toBe(number);
});

test.each([
  ["", "en"],
  ["12,00", "en"],
  ["12.000", "en"],
  ["12,000", "pt-BR"],
  ["1,2000", "en"],
  [",000", "en"],
  ["-3", "en"],
  ["1e3", "en"],
  ["ten", "en"],
  ["99999999999999999999", "en"],
])("%j in %s is not a whole number", (text, language) => {
  expect(readWholeNumber(text, language)).toBeUndefined();
});
