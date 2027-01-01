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

const NAMES = [
  "Jacaré Esports",
  "Tijolo",
  "Pavio",
  "Pipa",
  "Faísca",
  "Roamer",
  "Wednesday 10 February",
];
const isPhone = (page: Page) => (page.viewportSize()?.width ?? 0) < 600;

/** The players under a title, as a table or as a list. */
const players = (page: Page, title: string) =>
  isPhone(page)
    ? page.getByRole("list", { name: title }).getByRole("listitem")
    : page.getByRole("table", { name: title }).getByRole("rowgroup").last().getByRole("row");

async function openSquad(page: Page, answer = ""): Promise<void> {
  await page.goto(`/${answer}#/squad`);
  await expect(page.getByRole("heading", { level: 1, name: "Squad" })).toBeVisible();
}

/** Opens the squad in another language. */
async function openSquadIn(page: Page, language: string): Promise<void> {
  await page.goto("/#/settings");
  await page.getByRole("combobox").click();
  await page.getByRole("option", { name: language }).click();
  await page.locator('a[href="#/squad"]').click();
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

test("the squad shows how each player feels", async ({ page }) => {
  await openSquad(page);
  for (const view of ["List", "Cards"]) {
    await page.getByRole("radio", { name: view }).click();
    for (const feeling of ["High", "Very low", "Okay", "Very high"]) {
      await expect(page.getByRole("img", { name: feeling, exact: true })).toBeVisible();
    }
  }
  await expect(page.getByRole("listitem").filter({ hasText: "Tijolo" })).toHaveText(/Morale/);
});

/** The picture beside a starter's name, which only shows if its file is good. */
const pictureOf = (page: Page, name: string) =>
  players(page, "Starters").filter({ hasText: name }).locator("img");
const silhouetteOf = (page: Page, name: string) =>
  players(page, "Starters").filter({ hasText: name }).locator('svg[viewBox="0 0 96 96"]');

// spec: PLYR-009
// spec: PLYR-013
test("a player has their picture, or a silhouette", async ({ page }) => {
  await openSquad(page);
  await expect(pictureOf(page, "Pavio")).toBeVisible();
  await expect(pictureOf(page, "Pavio")).not.toHaveJSProperty("naturalWidth", 0);
  await expect(silhouetteOf(page, "Pavio")).toHaveCount(0);
  await expect(silhouetteOf(page, "Tijolo")).toBeVisible();
  await expect(pictureOf(page, "Tijolo")).toHaveCount(0);
});

test("a large picture keeps every pixel when a list makes it small", async ({ page }) => {
  await openSquad(page, "?pictures=large");
  const picture = pictureOf(page, "Pavio");
  await expect(picture).not.toHaveJSProperty("naturalWidth", 512);
  const { shown, width, colour } = await picture.evaluate((element: HTMLImageElement) => {
    const canvas = document.createElement("canvas");
    const context = canvas.getContext("2d");
    context?.drawImage(element, 0, 0);
    const width = element.naturalWidth;
    const shown = element.clientWidth * window.devicePixelRatio;
    return { shown, width, colour: context?.getImageData(5, 5, 1, 1).data[0] ?? 0 };
  });
  expect(width).toBeGreaterThanOrEqual(shown);
  expect(width).toBeLessThan(shown * 2);
  expect(colour).toBeGreaterThan(100);
  expect(colour).toBeLessThan(155);
});

for (const pictures of ["broken", "damaged"]) {
  test(`the squad still shows when its pictures are ${pictures}`, async ({ page }) => {
    await openSquad(page, `?pictures=${pictures}`);
    await expect(silhouetteOf(page, "Pavio")).toBeVisible({ timeout: 15_000 });
    await expect(pictureOf(page, "Pavio")).toHaveCount(0);
  });
}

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
  await openSquadIn(page, "Português");
  await expect(players(page, "Titulares")).toHaveText([/Topo/, /Meio/, /Roamer/]);
});

test("translates everything and fits longer text", async ({ page }) => {
  await openSquadIn(page, "Pseudo");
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
  await openSquad(page, "?squad=empty");
  await expect(page.getByText("No players yet")).toBeVisible();
  await expect(page.getByText("No substitutes yet")).toBeVisible();
  await expect(page.getByText("Average age")).toBeHidden();
  await expectAccessible(page);
});

test("a squad that can't be read can be tried again", async ({ page }) => {
  await openSquad(page, "?squad=broken");
  await expect(page.getByRole("alert")).toContainText("The squad couldn't be read.");
  await expectAccessible(page);
  await page.evaluate(() => window.history.replaceState(null, "", "/#/squad"));
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(players(page, "Starters")).toHaveCount(3);
});

test("a squad that is gone is an error, not a wait", async ({ page }) => {
  await openSquad(page, "?squad=none");
  await expect(page.getByRole("alert")).toContainText("The squad couldn't be read.");
});
