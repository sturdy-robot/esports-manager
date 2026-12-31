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

/** Picks a language with the keyboard only. */
async function pickLanguage(page: Page, name: string): Promise<void> {
  await page.keyboard.press("Tab");
  await expect(page.getByRole("button", { name: "Use" })).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(page.getByRole("combobox")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("listbox")).toBeVisible();
  await page.keyboard.type(name);
  await expect(page.getByRole("option", { name })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("listbox")).toBeHidden();
}

test.beforeEach(async ({ page }) => {
  await page.goto("/");
  await expect(page.getByText(/1\.2\.3/)).toBeVisible();
});

test("shows the title and version, and is accessible", async ({ page }) => {
  await expect(page.getByRole("heading", { name: "eSports Manager" })).toBeVisible();
  await expect(page.getByText("Version")).toBeVisible();
  await expectAccessible(page);
  await expectTouchSized(page);
  await expectNothingClipped(page);
});

test("changes the language with the keyboard only", async ({ page }) => {
  await pickLanguage(page, "Português");
  await expect(page.getByText("Versão")).toBeVisible();
  await expect(page.locator("html")).toHaveAttribute("lang", "pt-BR");
  await expect(page.getByRole("combobox")).toBeFocused();
  await expectAccessible(page);
});

test("the open language list is accessible and easy to touch", async ({ page }) => {
  await page.getByRole("combobox").click();
  await expect(page.getByRole("listbox")).toBeVisible();
  await expectAccessible(page, "[role=listbox]");
  await expectTouchSized(page);
});

test("translates everything and fits longer text", async ({ page }) => {
  await pickLanguage(page, "Pseudo");
  await expectAllTranslated(page, ["Pseudo"]);
  await expectNothingClipped(page);
});

test("fits text at 200%", async ({ page }) => {
  await page.addStyleTag({ content: "html { font-size: 200%; }" });
  await expectNothingClipped(page);
});
