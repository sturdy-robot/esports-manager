// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "vitest";
import {
  articleAddress,
  articleIn,
  isIn,
  messageAddress,
  messageIn,
  playerAddress,
  playerIn,
  tournamentAddress,
  tournamentIn,
} from "./address";

test("the address of a tournament has its id", () => {
  const address = tournamentAddress("tournament:cup");
  expect(address).toBe("#/tournaments/tournament:cup");
  expect(tournamentIn(address)).toBe("tournament:cup");
});

test("other addresses have no tournament", () => {
  expect(tournamentIn("#/tournaments")).toBeUndefined();
  expect(tournamentIn("#/squad")).toBeUndefined();
});

test("the address of a player has their id", () => {
  const address = playerAddress("player:pavio");
  expect(address).toBe("#/players/player:pavio");
  expect(playerIn(address)).toBe("player:pavio");
  expect(playerIn("#/squad")).toBeUndefined();
});

test("a page belongs to the place it opens from", () => {
  expect(isIn("#/tournaments", "#/tournaments")).toBe(true);
  expect(isIn("#/tournaments", "#/tournaments/tournament:cup")).toBe(true);
  expect(isIn("#/tournaments", "#/tournaments-old")).toBe(false);
  expect(isIn("#/squad", "#/tournaments")).toBe(false);
});

test("the address of a message has its number", () => {
  expect(messageAddress(12)).toBe("#/inbox/12");
  expect(messageIn("#/inbox/12")).toBe(12);
  for (const address of [
    "#/inbox",
    "#/inbox/",
    "#/inbox/0",
    "#/inbox/1.5",
    "#/inbox/x",
    "#/squad",
  ]) {
    expect(messageIn(address)).toBeUndefined();
  }
});

test("the address of an article has its number", () => {
  expect(articleAddress(7)).toBe("#/news/7");
  expect(articleIn("#/news/7")).toBe(7);
  expect(articleIn("#/news")).toBeUndefined();
  expect(articleIn("#/inbox/7")).toBeUndefined();
});
