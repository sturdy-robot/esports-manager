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

const NAMES = ["Jacaré Esports", "Tijolo", "Pavio", "Pipa", "Faísca", "Roamer"];
const isPhone = (page: Page) => (page.viewportSize()?.width ?? 0) < 600;

/** The players under a title, as a table or as a list. */
const players = (page: Page, title: string) =>
  isPhone(page)
    ? page.getByRole("list", { name: title }).getByRole("listitem")
    : page.getByRole("table", { name: title }).getByRole("rowgroup").last().getByRole("row");

async function openSquad(page: Page, address = "/"): Promise<void> {
  await page.goto(address);
  await page.getByRole("button", { name: "Squad" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Squad" })).toBeFocused();
}

for (const colorScheme of ["dark", "light"] as const) {
  test(`both views are accessible in the ${colorScheme} theme`, async ({ page }) => {
    await page.emulateMedia({ colorScheme });
    await openSquad(page);
    for (const view of ["List", "Cards"]) {
      await page.getByRole("radio", { name: view }).click();
      await expectAccessible(page);
      await expectTouchSized(page);
      await expectNothingClipped(page);
    }
  });
}

// spec: MTCH-009
test("starters and substitutes have their own lists", async ({ page }) => {
  await openSquad(page);
  await expect(players(page, "Starters")).toHaveText([/Tijolo.*Top/, /Pavio.*Mid/, /Pipa/]);
  await expect(players(page, "Substitutes")).toHaveText([/Faísca.*Mid.*55/]);
  await expect(page.getByRole("definition")).toHaveText([/4/, /20\.5/]);
});

test("the columns of both tables line up", async ({ page }) => {
  test.skip(isPhone(page), "a phone has no columns");
  await openSquad(page);
  const places = (title: string) =>
    page
      .getByRole("table", { name: title })
      .getByRole("columnheader")
      .evaluateAll((cells) => cells.map((cell) => cell.getBoundingClientRect().x));
  expect(await places("Starters")).toEqual(await places("Substitutes"));
});

// spec: PKGE-016
test("a role from a mod keeps its name in every language", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("combobox").click();
  await page.getByRole("option", { name: "Português" }).click();
  await page.getByRole("button", { name: "Equipe" }).click();
  await expect(players(page, "Titulares")).toHaveText([/Topo/, /Meio/, /Roamer/]);
});

// spec: SETT-007
test("the colours of the OVR follow the user's choice", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("radio", { name: "Coloured tiles" }).click();
  await page.getByRole("button", { name: "Squad" }).click();
  await expect(players(page, "Starters").first().getByText("78", { exact: true })).toHaveCSS(
    "background-color",
    "rgb(242, 207, 74)",
  );
});

test("the way back keeps the choices and the focus", async ({ page }) => {
  await page.emulateMedia({ colorScheme: "dark" });
  await page.goto("/");
  await page.getByRole("button", { name: "Use light colours" }).click();
  await page.getByRole("button", { name: "Squad" }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
  await page.getByRole("button", { name: "Back" }).press("Enter");
  await expect(page.getByRole("heading", { name: "eSports Manager" })).toBeFocused();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
});

test("translates everything and fits longer text", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("combobox").click();
  await page.getByRole("option", { name: "Pseudo" }).click();
  await page.getByRole("button", { name: /S.úád/i }).click();
  for (const view of [0, 1]) {
    await page.getByRole("radio").nth(view).click();
    await expectAllTranslated(page, NAMES);
    await expectNothingClipped(page);
  }
});

test("fits text at 200%", async ({ page }) => {
  await openSquad(page);
  await page.addStyleTag({ content: "html { font-size: 200%; }" });
  await expectNothingClipped(page);
  await page.getByRole("radio", { name: "Cards" }).click();
  await expectNothingClipped(page);
});

test("a team without players says so", async ({ page }) => {
  await openSquad(page, "/?squad=empty");
  await expect(page.getByText("No players yet")).toBeVisible();
  await expect(page.getByText("No substitutes yet")).toBeVisible();
  await expect(page.getByText("Average age")).toBeHidden();
  await expectAccessible(page);
});

test("a squad that can't be read can be tried again", async ({ page }) => {
  await openSquad(page, "/?squad=broken");
  await expect(page.getByRole("alert")).toContainText("The squad couldn't be read.");
  await expectAccessible(page);
  await page.evaluate(() => window.history.replaceState(null, "", "/"));
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(players(page, "Starters")).toHaveCount(3);
});

test("a squad that is gone is an error, not a wait", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("button", { name: "Squad" })).toBeVisible();
  await page.evaluate(() => window.history.replaceState(null, "", "/?squad=none"));
  await page.getByRole("button", { name: "Squad" }).click();
  await expect(page.getByRole("alert")).toContainText("The squad couldn't be read.");
});

test("outside a career there is no squad to open", async ({ page }) => {
  await page.goto("/?squad=none");
  await expect(page.getByText(/1\.2\.3/)).toBeVisible();
  await expect(page.getByRole("button", { name: "Squad" })).toBeHidden();
});
