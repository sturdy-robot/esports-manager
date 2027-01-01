// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "vitest";
import type { SavedGame } from "../../bindings";
import { groupsOf } from "./groups";

const SAVE: SavedGame = { id: "a", title: "automatic", today: "2027-02-10", made: 1 };
const CAREER = {
  id: "1",
  coach: "Rafa Moraes",
  team: { id: "team:us", name: "Us", logo: null },
  world: [],
  saves: [SAVE],
};

test("saves that can't be read come last, and only if there are any", () => {
  const games = { careers: [CAREER], unreadable: [], longest_name: 40 };
  expect(groupsOf(games, {}).map(({ id }) => id)).toEqual(["1"]);
  const broken = { ...games, unreadable: [{ id: "b", detail: "No tables" }] };
  const [, last] = groupsOf(broken, {});
  expect(last).toEqual({
    id: "unreadable",
    career: undefined,
    rows: [{ id: "b", save: undefined, problem: "No tables" }],
  });
});

test("a save that didn't load keeps its problem", () => {
  const games = { careers: [CAREER], unreadable: [], longest_name: 40 };
  const [group] = groupsOf(games, { a: "A skill of 0" });
  expect(group?.rows).toEqual([{ id: "a", save: SAVE, problem: "A skill of 0" }]);
});
