// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "vitest";
import { pseudolocalize } from "./pseudo";

test("accents and stretches a text", () => {
  expect(pseudolocalize("Loading")).toBe("Lóádíñg~~~");
});

test("leaves an empty text empty", () => {
  expect(pseudolocalize("")).toBe("");
});
