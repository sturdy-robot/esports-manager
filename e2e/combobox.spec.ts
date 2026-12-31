// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, type Page, test } from "@playwright/test";
import { expectAccessible, expectNothingClipped, expectTouchSized } from "./checks";

const champion = (page: Page) => page.getByRole("combobox", { name: "Champion to practise" });
const opponent = (page: Page) => page.getByRole("combobox", { name: "Opponent" });

test.beforeEach(async ({ page }) => {
  await page.goto("/#gallery");
  await expect(page.getByRole("heading", { name: "Searchable lists" })).toBeVisible();
});

test("typing filters the list and says how many are left", async ({ page }) => {
  const field = champion(page);
  await expect(field).toHaveAttribute("aria-expanded", "false");
  await field.pressSequentially("co");
  await expect(field).toHaveAttribute("aria-expanded", "true");
  await expect(page.getByRole("option")).toHaveCount(3);
  await expect(page.getByRole("status").filter({ hasText: /3.* champions/ })).toBeVisible();
  await expect(page.locator("mark")).toHaveText(["Co", "Co", "co"]);
  await expectAccessible(page);
  await expectTouchSized(page);
  await expectNothingClipped(page);
});

test("the keyboard picks an option while the focus stays in the field", async ({ page }) => {
  const field = champion(page);
  await field.pressSequentially("co");
  await field.press("ArrowDown");
  const second = page.getByRole("option", { name: /Cobre/ });
  await expect(field).toHaveAttribute(
    "aria-activedescendant",
    String(await second.getAttribute("id")),
  );
  await field.press("Enter");
  await expect(field).toHaveValue("Cobre");
  await expect(field).toBeFocused();
  await expect(page.getByRole("listbox")).toBeHidden();
  await field.press("ArrowDown");
  await expect(page.getByRole("option", { name: /Cobre/ })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await expect(page.getByRole("option")).toHaveCount(6);
});

test("the arrow keys go around the ends", async ({ page }) => {
  const field = champion(page);
  await field.press("ArrowUp");
  const last = page.getByRole("option").last();
  await expect(field).toHaveAttribute(
    "aria-activedescendant",
    String(await last.getAttribute("id")),
  );
  await field.press("ArrowDown");
  const first = page.getByRole("option").first();
  await expect(field).toHaveAttribute(
    "aria-activedescendant",
    String(await first.getAttribute("id")),
  );
});

test("a click picks an option", async ({ page }) => {
  await champion(page).click();
  await page.getByRole("option", { name: /Mira/ }).click();
  await expect(champion(page)).toHaveValue("Mira");
  await expect(page.getByRole("listbox")).toBeHidden();
});

test("Escape and leaving put the chosen option back", async ({ page }) => {
  const field = champion(page);
  await field.fill("Mira");
  await field.press("Enter");
  await field.fill("co");
  await field.press("Escape");
  await expect(page.getByRole("listbox")).toBeHidden();
  await expect(field).toHaveValue("Mira");
  await field.fill("co");
  await page.getByRole("heading", { name: "Searchable lists" }).click();
  await expect(page.getByRole("listbox")).toBeHidden();
  await expect(field).toHaveValue("Mira");
});

test("nothing found says what to do", async ({ page }) => {
  await champion(page).fill("xyz");
  const message = page.getByRole("status").filter({ hasText: /No champion called .*xyz/ });
  await expect(message).toBeVisible();
  await expect(message).toContainText("Check the spelling, or clear the search.");
  await expect(page.getByRole("option")).toHaveCount(0);
  await champion(page).press("Enter");
  await expect(champion(page)).toHaveValue("xyz");
});

test("an option that can't be picked says why", async ({ page }) => {
  const field = opponent(page);
  await field.click();
  await expect(page.getByRole("group", { name: "Unlikely" })).toBeVisible();
  const refused = page.getByRole("option", { name: /Trovão.*Refused last week/ });
  await expect(refused).toHaveAttribute("aria-disabled", "true");
  await refused.click({ force: true });
  await expect(field).toHaveValue("");
  await field.fill("trovao");
  await field.press("Enter");
  await expect(page.getByRole("listbox")).toBeVisible();
  await expect(field).toHaveValue("trovao");
  await expectAccessible(page);
});
