// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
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

test("a dialog closes with Escape, and not with a press outside", async ({ page }) => {
  const name = "Which part of your picture?";
  const dialog = page.getByRole("dialog", { name });
  await page.getByRole("button", { name }).click();
  await expect(dialog).toBeVisible();
  await page.mouse.click(2, 2);
  await expect(dialog).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(page.getByRole("button", { name })).toBeFocused();
});

for (const colorScheme of ["dark", "light"] as const) {
  test(`a question starts on its safe answer in the ${colorScheme} theme`, async ({ page }) => {
    await page.emulateMedia({ colorScheme });
    const release = page.getByRole("button", { name: "Release" });
    await release.click();
    const question = page.getByRole("alertdialog", { name: "Release Tijolo?" });
    await expect(question).toHaveAccessibleDescription(/You can't undo this/);
    await expect(question.getByRole("button", { name: "Keep it" })).toBeFocused();
    await expectAccessible(page, "[role=alertdialog]");
    await expectTouchSized(page);
    await page.keyboard.press("Enter");
    await expect(question).toBeHidden();
    await expect(release).toBeFocused();
  });
}

test("every text is translated and longer text fits", async ({ page }) => {
  await page.getByRole("combobox", { name: "Language" }).click();
  await page.getByRole("option", { name: "Pseudo" }).click();
  await expectAllTranslated(page, ["Pseudo", "Tijolo", "Abraço", "Jacaré Esports"]);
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

// spec: SETT-006
test("pointing at an icon shows its name, with or without the word", async ({ page }) => {
  await page.getByRole("img", { name: "Terrible", exact: true }).hover();
  await expect(page.getByRole("tooltip")).toHaveText("Terrible");
  await page.mouse.move(0, 0, { steps: 40 });
  await expect(page.getByRole("tooltip")).toBeHidden();
  await page.getByText("Terrible", { exact: true }).locator("svg").hover();
  await expect(page.getByRole("tooltip")).toHaveText("Terrible");
});

// spec: SETT-006
test("an icon without its word shows its name on focus", async ({ page }) => {
  await page.getByRole("img", { name: "Very high", exact: true }).focus();
  await expect(page.getByRole("tooltip")).toHaveText("Very high");
  await page.keyboard.press("Tab");
  // The players have a tile with that name too.
  await expect(page.locator(":focus")).toHaveAccessibleName("High");
  await expect(page.getByRole("tooltip")).toHaveText("High");
});

// spec: SETT-006
test("holding a finger on an icon shows its name", async ({ page }) => {
  const icon = page.getByRole("img", { name: "Perfect", exact: true });
  const finger = { pointerType: "touch", bubbles: true };
  await icon.dispatchEvent("pointerdown", finger);
  await expect(page.getByRole("tooltip")).toHaveText("Perfect");
  await icon.dispatchEvent("pointerup", finger);
  await icon.dispatchEvent("click");
  await expect(page.getByRole("tooltip")).toHaveText("Perfect");
});

test("every scale has a name without the word beside it", async ({ page }) => {
  const names = ["Very high", "Very low", "Hot", "Cold", "Terrible", "Perfect", "Won", "Lost"];
  for (const name of names) {
    await expect(page.getByRole("img", { name, exact: true })).toBeVisible();
  }
});

test("the last matches are read out as one list, in the user's language", async ({ page }) => {
  const row = page.getByRole("img", {
    name: /^Last matches, newest at the end: .*Won, Drawn, Lost/,
  });
  await expect(row).toHaveText("WWWDL");
  await page.getByRole("combobox", { name: "Language" }).click();
  await page.getByRole("option", { name: "Português (Brasil)" }).click();
  await expect(page.getByRole("img", { name: /Vitória, Empate, Derrota/ })).toHaveText("VVVED");
});
