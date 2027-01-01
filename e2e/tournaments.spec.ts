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

/** Names that come from the world, so no language changes them. */
const NAMES = [
  "Jacaré Esports",
  "Lagoon League",
  "Lagoon Cup",
  "Split 1",
  "RIO",
  "League of the River",
  "Tides",
  "First Summit",
  "Brazil",
  "Korea",
  "China",
  "Regular season",
  "Play-in",
  "Playoffs",
  "Boitatá",
  "Café Preto",
  "Capivara Esports",
  "Chaleira",
  "Garoa",
  "Pipoca",
  "Trovoada",
  // Only a date, which the pseudo-language leaves alone.
  "Saturday 16 January",
  "Saturday 23 January",
  "Saturday 30 January",
  "Saturday 6 February",
  "Wednesday 10 February",
  "Saturday 13 February",
];
const LEAGUE = "#/tournaments/tournament:lagoon";
const isPhone = (page: Page) => (page.viewportSize()?.width ?? 0) < 600;
const title = (page: Page, name: string) => page.getByRole("heading", { level: 1, name });

async function openList(page: Page, answer = ""): Promise<void> {
  await page.goto(`/${answer}#/tournaments`);
  await expect(title(page, "Tournaments")).toBeVisible();
}

async function openLeague(page: Page): Promise<void> {
  await page.goto(`/${LEAGUE}`);
  await expect(title(page, "Lagoon League")).toBeVisible();
}

/** Opens a page in another language. */
async function openIn(page: Page, language: string, address: string): Promise<void> {
  await page.goto("/#/settings");
  await page.getByRole("combobox").click();
  await page.getByRole("option", { name: language }).click();
  await page.evaluate((to) => {
    window.location.hash = to;
  }, address);
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
}

/** The tournaments under a title, as a table or as a list. */
const lines = (page: Page, name: string) =>
  isPhone(page)
    ? page.getByRole("list", { name }).getByRole("listitem")
    : page.getByRole("table", { name }).getByRole("rowgroup").last().getByRole("row");

/** One group of the league's table: its title, then its teams. */
const group = (page: Page, number: number) =>
  page
    .getByRole("table", { name: "Regular season" })
    .getByRole("rowgroup")
    .nth(number)
    .getByRole("row");

const matchesOf = (page: Page, name: RegExp) =>
  page.getByRole("region", { name }).getByRole("listitem");

for (const colorScheme of ["dark", "light"] as const) {
  test(`every view is accessible in the ${colorScheme} theme`, async ({ page }) => {
    const check = async () => {
      await expectAccessible(page);
      await expectTouchSized(page);
      await expectNothingClipped(page);
    };
    await page.emulateMedia({ colorScheme });
    await openList(page);
    await check();
    await openLeague(page);
    await check();
    await page.getByRole("button", { name: "All match days" }).click();
    await check();
    await page.getByRole("tab", { name: "Playoffs" }).click();
    await check();
  });
}

test("the list says what happens in each tournament", async ({ page }) => {
  await openList(page);
  await expect(lines(page, "Leagues")).toHaveText([
    /^Lagoon League.*your league.*Brazil.*8.*Match day .5., today/,
    /RIO.*Korea.*10.*Playoffs/,
    /Tides.*China.*14.*The season is over/,
  ]);
  await expect(lines(page, "International")).toHaveText([/First Summit.*8.*Starts on .8 March/]);
});

test("a tournament opens from the list, and goes back", async ({ page }) => {
  await openList(page);
  await page.getByRole("main").getByRole("link", { name: "Lagoon League" }).click();
  await expect(title(page, "Lagoon League")).toBeFocused();
  // The place in the bar stays the current one.
  const place = page.locator('nav a[href="#/tournaments"]');
  await expect(place).toHaveAttribute("aria-current", "page");
  await page.getByRole("link", { name: "Tournaments" }).and(page.locator("main a")).click();
  await expect(title(page, "Tournaments")).toBeFocused();
});

// spec: COMP-005
test("the table is split by where the places lead", async ({ page }) => {
  await openLeague(page);
  await expect(group(page, 1)).toHaveText([
    /^Playoffs.*The first two skip round 1/,
    /1.*Jacaré Esports.*your team.*3.*1/,
    /2.*Capivara Esports/,
    /3.*Chaleira/,
    /4.*Trovoada/,
  ]);
  await expect(group(page, 2).first()).toHaveText(/^Play-in.*Two more places in .Playoffs/);
  await expect(group(page, 2)).toHaveCount(4);
  await expect(group(page, 3)).toHaveText([/^Out/, /8.*Pipoca/]);
});

test("the next and the last match day are beside the table", async ({ page }) => {
  await openLeague(page);
  await expect(matchesOf(page, /^Match day .5., today$/).first()).toHaveText(
    /Jacaré Esports.*13.*Garoa/,
  );
  await expect(matchesOf(page, /^Match day .4.$/).nth(1)).toHaveText(
    /Garoa.*0.*1.*Capivara Esports/,
  );
  await expect(page.getByRole("region", { name: /^Match day/ })).toHaveCount(2);
});

test("all match days take the place of the table, and give it back", async ({ page }) => {
  await openLeague(page);
  await page.getByRole("button", { name: "All match days" }).click();
  await expect(page.getByRole("region", { name: /^Match day/ })).toHaveCount(6);
  await expect(page.getByRole("button", { name: "Table" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("table", { name: "Regular season" })).toBeVisible();
  await expect(page.getByRole("button", { name: "All match days" })).toBeFocused();
});

test("a stage without teams says when it is played", async ({ page }) => {
  await openLeague(page);
  await page.getByRole("tab", { name: "Regular season" }).focus();
  await page.keyboard.press("End");
  await expect(page.getByRole("tabpanel", { name: "Playoffs" })).toContainText(
    /From .20 February. to .28 February/,
  );
});

// spec: COMP-013
test("the calendar of the next split isn't out yet", async ({ page }) => {
  await openLeague(page);
  await page.getByRole("radio", { name: "Split 1" }).click();
  await expect(page.getByRole("radio", { name: "Split 1" })).toBeChecked();
  await expect(page.getByRole("table")).toHaveCount(0);
  await expect(page.getByRole("tabpanel")).toContainText(
    "The calendar comes out when the split before it ends.",
  );
  await page.getByRole("radio", { name: "Lagoon Cup" }).click();
  await expect(page.getByRole("table", { name: "Regular season" })).toBeVisible();
});

test("translates everything and fits longer text", async ({ page }) => {
  for (const address of ["#/tournaments", LEAGUE]) {
    await openIn(page, "Pseudo", address);
    await expectAllTranslated(page, NAMES);
    await expectNothingClipped(page);
  }
  await page.getByRole("tabpanel").getByRole("button").click();
  await expectAllTranslated(page, NAMES);
  await expectNothingClipped(page);
});

test("the table's heads are short in Portuguese", async ({ page }) => {
  await openIn(page, "Português", LEAGUE);
  await expect(page.getByRole("columnheader", { name: "V", exact: true })).toBeVisible();
  await expectNothingClipped(page);
});

test("fits text at 200%", async ({ page }) => {
  for (const open of [openList, openLeague]) {
    await open(page);
    await page.addStyleTag({ content: "html { font-size: 200%; }" });
    await expectNothingClipped(page);
  }
  await page.getByRole("button", { name: "All match days" }).click();
  await expectNothingClipped(page);
});

test("a world without tournaments says so", async ({ page }) => {
  await openList(page, "?tournaments=none");
  await expect(page.getByText("No tournaments")).toBeVisible();
  await expectAccessible(page);
});

test("tournaments that can't be read can be tried again", async ({ page }) => {
  await openList(page, "?tournaments=broken");
  await expect(page.getByRole("alert")).toContainText("couldn't read your tournaments");
  await expectAccessible(page);
  await page.evaluate(() => window.history.replaceState(null, "", "/#/tournaments"));
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(lines(page, "Leagues")).toHaveCount(3);
});

test("a tournament that isn't there is an error", async ({ page }) => {
  await page.goto("/#/tournaments/tournament:gone");
  await expect(title(page, "Tournament")).toBeVisible();
  await expect(page.getByRole("alert")).toContainText("couldn't open this tournament");
});
