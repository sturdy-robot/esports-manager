// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "vitest";
import { OFFER } from "../../test/offer";
import { choicesOf, firstDraft, nameProblem } from "./choices";

test("a career needs an answer to every question", () => {
  const draft = { ...firstDraft(OFFER), name: "Rafa", ownPicture: "data:," };
  expect(choicesOf(draft)).toBeUndefined();
  expect(choicesOf({ ...draft, country: "BR" })).toBeUndefined();
  expect(choicesOf({ ...draft, pronouns: "she" })).toBeUndefined();
  expect(choicesOf({ ...draft, country: "BR", pronouns: "she" })).toEqual({
    name: "Rafa",
    pronouns: "she",
    country: "BR",
    picture: { drawn: "picture:coach_1" },
    background: "background:analyst",
    team: draft.team,
    start: "season",
  });
});

test("a name has 1 to 40 letters", () => {
  expect(nameProblem("", 40)).toBe("empty");
  expect(nameProblem("  ", 40)).toBe("empty");
  expect(nameProblem(" Rafa Moraes ", 40)).toBeUndefined();
  expect(nameProblem("é".repeat(40), 40)).toBeUndefined();
  // This letter counts as two in JavaScript.
  expect(nameProblem("𝒜".repeat(40), 40)).toBeUndefined();
  expect(nameProblem("é".repeat(41), 40)).toBe("long");
});
