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

const DATA = ["Pseudo", "Jacaré Esports", "Wednesday 10 February"];

/** Picks a language with the keyboard only. */
async function pickLanguage(page: Page, name: string): Promise<void> {
  await page.getByRole("combobox").focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("listbox")).toBeVisible();
  await page.keyboard.type(name);
  await expect(page.getByRole("option", { name })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("listbox")).toBeHidden();
}

for (const address of ["/#/settings", "/?career=none#/settings"]) {
  test.describe(address, () => {
    test.beforeEach(async ({ page }) => {
      await page.goto(address);
      await expect(page.getByRole("heading", { level: 1, name: "Settings" })).toBeVisible();
    });

    test("is accessible in both themes", async ({ page }) => {
      for (const theme of ["Dark", "Light"]) {
        await page.getByRole("radio", { name: theme }).click();
        await expect(page.locator("html")).toHaveAttribute("data-theme", theme.toLowerCase());
        await expectAccessible(page);
        await expectTouchSized(page);
        await expectNothingClipped(page);
      }
    });

    test("translates everything and fits longer text", async ({ page }) => {
      await pickLanguage(page, "Pseudo");
      await expectAllTranslated(page, DATA);
      await expectNothingClipped(page);
    });

    test("fits text at 200%", async ({ page }) => {
      await page.addStyleTag({ content: "html { font-size: 200%; }" });
      await expectNothingClipped(page);
    });

    test("goes to the main menu and keeps the choices", async ({ page }) => {
      await page.getByRole("radio", { name: "Dark" }).click();
      await page.getByRole("button", { name: "Main menu" }).press("Enter");
      await expect(page.getByRole("heading", { name: "eSports Manager" })).toBeFocused();
      await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
    });
  });
}

test("changes the language with the keyboard only", async ({ page }) => {
  await page.goto("/#/settings");
  await pickLanguage(page, "Português");
  await expect(page.getByRole("heading", { level: 1, name: "Configurações" })).toBeVisible();
  await expect(page.getByText("Quarta-feira, 10 de fevereiro")).toBeVisible();
  await expect(page.locator("html")).toHaveAttribute("lang", "pt-BR");
  await expect(page.getByRole("combobox")).toBeFocused();
  await expectAccessible(page);
});

test("the open language list is accessible and easy to touch", async ({ page }) => {
  await page.goto("/#/settings");
  await page.getByRole("combobox").click();
  await expect(page.getByRole("listbox")).toBeVisible();
  await expectAccessible(page, "[role=listbox]");
  await expectTouchSized(page);
});

test("the theme follows the system until the user chooses", async ({ page }) => {
  await page.emulateMedia({ colorScheme: "light" });
  await page.goto("/#/settings");
  const root = page.locator("html");
  await expect(page.getByRole("radio", { name: "System" })).toBeChecked();
  await page.emulateMedia({ colorScheme: "dark" });
  await expect(root).toHaveAttribute("data-theme", "dark");
  await page.getByRole("button", { name: "Use light colours" }).click();
  await expect(page.getByRole("radio", { name: "Light" })).toBeChecked();
  await page.getByRole("radio", { name: "System" }).click();
  await expect(root).toHaveAttribute("data-theme", "dark");
});

// spec: SETT-007
test("the colours of the OVR follow the user's choice", async ({ page }) => {
  await page.goto("/#/settings");
  await page.getByRole("radio", { name: "Coloured tiles" }).click();
  await page.getByRole("link", { name: "Squad" }).click();
  await expect(page.getByText("78", { exact: true }).filter({ visible: true })).toHaveCSS(
    "background-color",
    "rgb(242, 207, 74)",
  );
});

test.describe("a settings file that can't be read", () => {
  // spec: SETT-005
  for (const address of ["/?settings=broken", "/?settings=broken#/settings"]) {
    test(`is reported once at ${address}`, async ({ page }) => {
      await page.goto(address);
      const banner = page.getByText(/settings\.broken\.ron/);
      await expect(banner).toBeVisible();
      await expectAccessible(page);
      await expectTouchSized(page);
      await expectNothingClipped(page);
      await page.getByRole("button", { name: "Got it" }).press("Enter");
      await expect(banner).toBeHidden();
      await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
    });
  }

  test("is reported in the user's language, and fits at 200%", async ({ page }) => {
    await page.goto("/?settings=broken#/settings");
    await pickLanguage(page, "Pseudo");
    await expectAllTranslated(page, [...DATA, "settings.broken.ron"]);
    await page.addStyleTag({ content: "html { font-size: 200%; }" });
    await expectNothingClipped(page);
  });
});

test("a choice that isn't saved still counts, and can be saved again", async ({ page }) => {
  await page.goto("/?settings=full#/settings");
  await page.getByRole("radio", { name: "Dark" }).click();
  const alert = page.getByRole("alert");
  await expect(alert).toContainText("The disk is full.");
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await expectAccessible(page);
  await page.getByRole("button", { name: "Try again" }).press("Enter");
  await expect(alert).toBeHidden();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
});

test("the game works without the internet", async ({ page, context }) => {
  await page.goto("/?settings=full#/settings");
  await expect(page.getByRole("heading", { level: 1, name: "Settings" })).toBeVisible();
  await context.setOffline(true);
  // Both ask Rust for something for the first time.
  await page.getByRole("radio", { name: "Dark" }).click();
  await expect(page.getByRole("alert")).toBeVisible();
  await page.getByRole("link", { name: "Squad" }).click();
  await expect(page.getByText("Pavio").filter({ visible: true }).first()).toBeVisible();
});
