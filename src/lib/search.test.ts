// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "vitest";
import { findMatch } from "./search";

test.each([
  ["Corvo", "co", ["", "Co", "rvo"]],
  ["Turco", "co", ["Tur", "co", ""]],
  ["Pindaíba", "PINDAI", ["", "Pindaí", "ba"]],
  ["Trovao", "ão", ["Trov", "ao", ""]],
  ["Trova\u0303o", "vao", ["Tro", "va\u0303o", ""]],
  ["Straße", "e", ["Straß", "e", ""]],
  ["Corvo", "  co ", ["", "Co", "rvo"]],
  ["Big Bot", "g b", ["Bi", "g B", "ot"]],
  ["Corvo", "", ["Corvo", "", ""]],
  ["Corvo", "  ", ["Corvo", "", ""]],
])("%s has %j in it", (text, typed, parts) => {
  expect(findMatch(text, typed)).toEqual(parts);
});

test("a text without it has no match", () => {
  expect(findMatch("Corvo", "xyz")).toBeUndefined();
  expect(findMatch("Co", "corvo")).toBeUndefined();
});
