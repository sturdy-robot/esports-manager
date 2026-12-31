// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "@playwright/test";
import { expectAccessible } from "./checks";

test.beforeEach(async ({ page }) => {
  await page.goto("/#gallery");
  await expect(page.getByRole("heading", { name: "Fields" })).toBeVisible();
});

test("a text field shows its help until there is an error to fix", async ({ page }) => {
  const field = page.getByRole("textbox", { name: "Nickname" });
  await expect(field).toHaveAccessibleDescription("Shown everywhere in the game.");
  await expect(field).toHaveAttribute("aria-invalid", "false");
  await field.fill("P");
  await expect(field).toHaveAccessibleDescription("Use at least two letters.");
  await expect(field).toHaveAttribute("aria-invalid", "true");
  await expect(page.getByText("Shown everywhere in the game.")).toBeHidden();
  await expectAccessible(page);
  await field.fill("Pavio");
  await expect(field).toHaveAccessibleDescription("Shown everywhere in the game.");
});

test("pressing a label moves the focus to its field", async ({ page }) => {
  await page.getByText("Nickname", { exact: true }).click();
  await expect(page.getByRole("textbox", { name: "Nickname" })).toBeFocused();
});

test("a long text field takes several lines", async ({ page }) => {
  const field = page.getByRole("textbox", { name: "Notes" });
  await field.fill("One");
  await field.press("Enter");
  await field.pressSequentially("Two");
  await expect(field).toHaveValue("One\nTwo");
});

test("a checkbox works by its text and by keyboard", async ({ page }) => {
  const box = page.getByRole("checkbox", { name: "Exhaustion and burnout" });
  await expect(box).toBeChecked();
  await page.getByText("Exhaustion and burnout").click();
  await expect(box).not.toBeChecked();
  await box.press("Space");
  await expect(box).toBeChecked();
});

test("a checkbox for a group says when only some are chosen", async ({ page }) => {
  const all = page.getByRole("checkbox", { name: "All news" });
  await expect(all).toHaveAttribute("aria-checked", "mixed");
  await all.press("Space");
  await expect(all).toHaveAttribute("aria-checked", "true");
  await expect(page.getByRole("checkbox", { name: "Rival transfers" })).toBeChecked();
});

test("one choice out of a few moves with the arrow keys", async ({ page }) => {
  const group = page.getByRole("radiogroup", { name: "Start in" });
  await expect(group.getByRole("radio", { name: "January, first match soon" })).toBeChecked();
  await group.getByRole("radio", { name: "January, first match soon" }).focus();
  await page.keyboard.press("ArrowDown");
  await expect(group.getByRole("radio", { name: "November, build the roster" })).toBeChecked();
  await expect(group.getByRole("radio", { name: "November, build the roster" })).toBeFocused();
});

test("a setting names and explains its control", async ({ page }) => {
  const speed = page.getByRole("radiogroup", { name: "Speed" });
  await expect(speed).toHaveAccessibleDescription("It changes what you see, never the result.");
  await speed.getByText("Fast").click();
  await expect(speed.getByRole("radio", { name: "Fast" })).toBeChecked();
  await expect(speed.getByRole("radio", { name: "Normal" })).not.toBeChecked();
});

test("a switch applies at once and says whether it is on", async ({ page }) => {
  const roles = page.getByRole("switch", { name: "Words beside role icons" });
  await expect(roles).toBeChecked();
  await expect(roles).toHaveText("On");
  await roles.press("Space");
  await expect(roles).not.toBeChecked();
  await expect(roles).toHaveText("Off");
  await roles.click();
  await expect(roles).toHaveText("On");
});
