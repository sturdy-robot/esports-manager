// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "vitest";
import { ovrStep } from "./ovr";

test.each([
  [99, "90"],
  [90, "90"],
  [89, "80"],
  [80, "80"],
  [79, "70"],
  [70, "70"],
  [69, "60"],
  [60, "60"],
  [59, "low"],
  [1, "low"],
] as const)("an OVR of %i has the colour of %s", (ovr, step) => {
  expect(ovrStep(ovr)).toBe(step);
});
