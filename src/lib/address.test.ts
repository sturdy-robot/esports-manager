// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "vitest";
import { isIn, tournamentAddress, tournamentIn } from "./address";

test("the address of a tournament has its id", () => {
  const address = tournamentAddress("tournament:cup");
  expect(address).toBe("#/tournaments/tournament:cup");
  expect(tournamentIn(address)).toBe("tournament:cup");
});

test("other addresses have no tournament", () => {
  expect(tournamentIn("#/tournaments")).toBeUndefined();
  expect(tournamentIn("#/squad")).toBeUndefined();
});

test("a page belongs to the place it opens from", () => {
  expect(isIn("#/tournaments", "#/tournaments")).toBe(true);
  expect(isIn("#/tournaments", "#/tournaments/tournament:cup")).toBe(true);
  expect(isIn("#/tournaments", "#/tournaments-old")).toBe(false);
  expect(isIn("#/squad", "#/tournaments")).toBe(false);
});
