// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "vitest";
import { otherTheme, themeInUse } from "./theme";

test("follows the system until the user chooses", () => {
  expect(themeInUse(undefined, true)).toBe("dark");
  expect(themeInUse(undefined, false)).toBe("light");
});

test("the user's choice wins over the system", () => {
  expect(themeInUse("light", true)).toBe("light");
  expect(themeInUse("dark", false)).toBe("dark");
});

test("switches to the other theme", () => {
  expect(otherTheme("light")).toBe("dark");
  expect(otherTheme("dark")).toBe("light");
});
