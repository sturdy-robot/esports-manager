// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, type Page, test } from "@playwright/test";
import {
  expectAccessible,
  expectAllTranslated,
  expectNothingClipped,
  expectTouchSized,
} from "./checks";

// Fluent puts invisible direction marks around the number.
const pressed = (page: Page, times: number) =>
  page.getByText(new RegExp(`^Pressed \\W?${times}\\W? times$`));

test.beforeEach(async ({ page }) => {
  await page.goto("/#gallery");
  await expect(page.getByRole("heading", { name: "Components" })).toBeVisible();
});

for (const colorScheme of ["dark", "light"] as const) {
  test(`every component is accessible in the ${colorScheme} theme`, async ({ page }) => {
    await page.emulateMedia({ colorScheme });
    await expect(page.locator("html")).toHaveAttribute("data-theme", colorScheme);
    await expectAccessible(page);
    await expectTouchSized(page);
    await expectNothingClipped(page);
  });
}

test("every text is translated and longer text fits", async ({ page }) => {
  await page.getByRole("combobox").click();
  await page.getByRole("option", { name: "Pseudo" }).click();
  await expectAllTranslated(page, ["Pseudo"]);
  await expectNothingClipped(page);
});

test("text at 200% fits", async ({ page }) => {
  await page.addStyleTag({ content: "html { font-size: 200%; }" });
  await expectNothingClipped(page);
});

test("the theme switch wins over the system", async ({ page }) => {
  await page.emulateMedia({ colorScheme: "dark" });
  const body = page.locator("body");
  await expect(body).toHaveCSS("background-color", "rgb(19, 21, 24)");
  await page.getByRole("button", { name: "Use light colours" }).press("Enter");
  await expect(body).toHaveCSS("background-color", "rgb(236, 238, 241)");
  await expect(page.getByRole("button", { name: "Use dark colours" })).toBeFocused();
});

test("a button works with the keyboard", async ({ page }) => {
  const button = page.getByRole("button", { name: "Continue" });
  await button.press("Enter");
  await button.press("Space");
  await expect(pressed(page, 2)).toBeVisible();
});

test("a busy or unavailable button keeps the focus and does nothing", async ({ page }) => {
  for (const name of ["Sending the offer", "Invite to a tryout"]) {
    const button = page.getByRole("button", { name });
    await button.press("Enter");
    await button.dispatchEvent("click");
    await expect(button).toBeFocused();
    await expect(button).toBeDisabled();
  }
  await expect(pressed(page, 0)).toBeVisible();
});

test("an unavailable button says why", async ({ page }) => {
  await expect(
    page.getByRole("button", { name: "Invite to a tryout" }),
  ).toHaveAccessibleDescription("You already have a tryout running until Friday.");
});

test("an icon button shows its name on focus", async ({ page }) => {
  await page.getByRole("button", { name: "Release" }).focus();
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await expect(page.getByRole("button", { name: "More actions" })).toBeFocused();
  await expect(page.getByRole("tooltip")).toHaveText("More actions");
  await page.keyboard.press("Escape");
  await expect(page.getByRole("tooltip")).toBeHidden();
});

test("holding a finger on an icon button shows its name without pressing it", async ({ page }) => {
  const button = page.getByRole("button", { name: "More actions" });
  const finger = { pointerType: "touch", bubbles: true };
  await button.dispatchEvent("pointerdown", finger);
  await expect(page.getByRole("tooltip")).toHaveText("More actions");
  await button.dispatchEvent("pointerup", finger);
  await button.dispatchEvent("click");
  await expect(page.getByRole("tooltip")).toHaveText("More actions");
  await expect(pressed(page, 0)).toBeVisible();
  await button.dispatchEvent("pointerdown", finger);
  await button.dispatchEvent("pointerup", finger);
  await button.dispatchEvent("click");
  await expect(pressed(page, 1)).toBeVisible();
});

test("morale and form have a name without the word beside them", async ({ page }) => {
  for (const name of ["Very high", "Very low", "Hot", "Cold"]) {
    await expect(page.getByRole("img", { name, exact: true })).toBeVisible();
  }
});
