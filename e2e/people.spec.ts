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

const isPhone = (page: Page) => (page.viewportSize()?.width ?? 0) < 600;

test.beforeEach(async ({ page }) => {
  await page.goto("/#gallery");
  await expect(page.getByRole("heading", { name: "Components" })).toBeVisible();
});

test("a table becomes a list where there is no room for columns", async ({ page }) => {
  const table = page.getByRole("table", { name: "Players" });
  const list = page.getByRole("list", { name: "Players" });
  await expect(isPhone(page) ? list : table).toBeVisible();
  await expect(isPhone(page) ? table : list).toBeHidden();
  if (isPhone(page)) {
    await expect(list.getByRole("listitem").first()).toHaveText("TijoloTopMorale 78");
  } else {
    await expect(table.getByRole("rowheader")).toHaveText(["Tijolo", "Abraço"]);
    await expect(table.getByRole("row", { name: "Tijolo" })).toHaveText("TijoloTop2478");
  }
});

test("the least important column leaves first", async ({ page }) => {
  test.skip(isPhone(page), "a phone has no columns");
  await page.setViewportSize({ width: 760, height: 800 });
  const headers = page.getByRole("table", { name: "Players" }).getByRole("columnheader");
  await expect(headers).toHaveText(["Player", "Role", "OVR", "Morale"]);
  await page.setViewportSize({ width: 1100, height: 800 });
  await expect(headers).toHaveText(["Player", "Role", "Age", "OVR", "Morale"]);
});

test("the keyboard switches to cards", async ({ page }) => {
  await page.getByRole("radio", { name: "List" }).press("ArrowRight");
  await expect(page.getByRole("radio", { name: "Cards" })).toBeChecked();
  const cards = page.getByRole("list", { name: "Players" }).getByRole("listitem");
  await expect(cards).toHaveCount(2);
  await expect(cards.first().getByRole("heading")).toHaveText("Tijolo");
  await expect(cards.first().getByRole("definition").first()).toHaveText("78");
  await expectAccessible(page);
  await expectTouchSized(page);
  await expectNothingClipped(page);
});

test("cards fit text at 200%", async ({ page }) => {
  await page.getByRole("radio", { name: "Cards" }).click();
  await page.addStyleTag({ content: "html { font-size: 200%; }" });
  await expectNothingClipped(page);
});

test("cards are translated and fit longer words", async ({ page }) => {
  await page.getByRole("radio", { name: "Cards" }).click();
  await page.getByRole("combobox", { name: "Language" }).click();
  await page.getByRole("option", { name: "Pseudo" }).click();
  await expectAllTranslated(page, ["Pseudo", "Tijolo", "Abraço", "Jacaré Esports"]);
  await expectNothingClipped(page);
});

// spec: SETT-007
test("the OVR can be coloured numbers or tiles", async ({ page }) => {
  const people = isPhone(page)
    ? page.getByRole("list", { name: "Players" })
    : page.getByRole("table", { name: "Players" });
  const ovr = people.getByText("78", { exact: true });
  const background = () => ovr.evaluate((element) => getComputedStyle(element).backgroundColor);
  expect(await background()).toBe("rgba(0, 0, 0, 0)");
  await page.getByRole("radio", { name: "Coloured tiles" }).click();
  expect(await background()).toBe("rgb(242, 207, 74)");
  await expectAccessible(page);
  await expectNothingClipped(page);
});

test("an error can be tried again", async ({ page }) => {
  const error = page.getByRole("alert").filter({ hasText: "Your last save is safe." });
  await error.getByRole("button", { name: "Try again" }).click();
  await expect(error).toContainText(/tried again \W?1/);
});
