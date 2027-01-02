// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, type Page, test } from "@playwright/test";
import {
  expectAccessible,
  expectAllTranslated,
  expectNothingClipped,
  expectTouchSized,
  openIn,
} from "./checks";

const title = (page: Page, name: string | RegExp) =>
  page.getByRole("heading", { level: 1, name, exact: typeof name === "string" });
const main = (page: Page) => page.getByRole("main");
const isCompact = (page: Page) => (page.viewportSize()?.width ?? 0) < 640;

const PAGES = [
  ["the news", "/#/news", "News"],
  ["an article about a match", "/#/news/19", "Capivaras win match 19"],
  ["trash talk", "/#/news/11", /^Brasa calls out Pavio/],
  ["a satirical article", "/#/news/20", /^Bush number 20/],
  ["news before the first match", "/?news=none#/news", "News"],
  ["news that can't open", "/?news=broken#/news", "News"],
  ["an article that isn't there", "/#/news/99", "News"],
  ["More", "/#/more", "More"],
] as const;

for (const colorScheme of ["dark", "light"] as const) {
  for (const [name, address, heading] of PAGES) {
    test(`${name} is accessible in the ${colorScheme} theme`, async ({ page }) => {
      await page.emulateMedia({ colorScheme });
      await page.goto(address);
      await expect(title(page, heading)).toBeVisible();
      await expectAccessible(page);
      await expectTouchSized(page);
      await expectNothingClipped(page);
    });
  }
}

test("the newest article leads, and the others follow", async ({ page }) => {
  await page.goto("/#/news");
  const articles = main(page).getByRole("article");
  await expect(articles).toHaveCount(13);
  await expect(articles.first()).toContainText("Bush number 20");
  await expect(articles.first()).toContainText("Today");
  await expect(articles.nth(1)).toContainText("Capivaras win match 19");
  await expect(articles.nth(1)).toContainText("Yesterday");
  await expect(articles.nth(2)).toContainText("8 February");
  const older = page.getByRole("button", { name: "Show older news" });
  await older.click();
  await expect(articles).toHaveCount(20);
  await expect(older).toBeHidden();
});

test("an article opens from the list, and leads to others", async ({ page }) => {
  await page.goto("/#/news");
  await main(page).getByRole("button", { name: "Read the story" }).click();
  await expect(title(page, /^Bush number 20/)).toBeFocused();
  await main(page).getByRole("link", { name: "News" }).click();
  await expect(title(page, "News")).toBeFocused();
  await main(page).getByRole("link", { name: "Capivaras win match 19" }).click();
  await expect(title(page, "Capivaras win match 19")).toBeFocused();
  const article = main(page).getByRole("article");
  await expect(article).toContainText("Tuesday 9 February");
  await expect(article).toContainText("Capivaras beat Boitatá 2–1 in Cup.");
  await expect(article).toContainText("Pavio finished 9/2/5.");
  // spec: NEWS-027
  await expect(article.locator("p", { hasText: "Pavio" }).locator("img")).toBeVisible();
  // spec: PRES-017
  const quote = article.getByRole("blockquote");
  await expect(quote).toHaveText(/^“.*Pavio won it for Capivaras. The Cup is ours..*”$/);
  await expect(quote.locator("img, a")).toHaveCount(0);
  // The picture has the sides of the match, where the winner was second.
  await expect(article).toContainText("1–2");
  await expect(article.getByRole("link", { name: "Cup" })).toHaveAttribute(
    "href",
    "#/tournaments/tournament:cup",
  );
  const more = page.getByRole("region", { name: /More from .*Menos Esports/ });
  await expect(more.getByRole("link")).toHaveCount(3);
  await more.getByRole("link", { name: "Capivaras win match 17" }).click();
  await expect(title(page, "Capivaras win match 17")).toBeFocused();
});

// spec: NEWS-028
test("trash talk shows both players", async ({ page }) => {
  await page.goto("/#/news/11");
  await expect(title(page, /^Brasa calls out Pavio/)).toBeVisible();
  const article = main(page).getByRole("article");
  // The scene and a picture of each one. Brasa only has a silhouette.
  const scene = article.locator("[aria-hidden=true]").first();
  await expect(scene.locator("img")).toHaveCount(2);
  await expect(scene.locator("svg")).toHaveCount(1);
  await expect(scene).not.toContainText("–");
  await page.goto("/#/news");
  const small = main(page).getByRole("article").filter({ hasText: "Brasa calls out" });
  await expect(small.locator("img").first()).toBeVisible();
});

// spec: NEWS-015
test("an article follows the language", async ({ page }) => {
  await page.goto("/#/news/19");
  await expect(title(page, "Capivaras win match 19")).toBeVisible();
  await openIn(page, "Português", "#/news/19");
  await expect(title(page, "Capivaras vencem pela 19ª vez")).toBeVisible();
});

test("news that can't open can be tried again", async ({ page }) => {
  await page.goto("/?news=broken#/news");
  const alert = page.getByRole("alert");
  await expect(alert).toContainText("The news couldn't open");
  await expect(alert.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("a small window reaches the news from More", async ({ page }) => {
  test.skip(!isCompact(page), "a larger window has every place in its sidebar");
  await page.goto("/#/home");
  const bar = page.getByRole("navigation", { name: "Main" });
  const more = bar.getByRole("link", { name: "More" });
  await more.click();
  await expect(title(page, "More")).toBeFocused();
  await main(page).getByRole("link", { name: "News" }).click();
  await expect(title(page, "News")).toBeFocused();
  await expect(more).toHaveAttribute("aria-current", "page");
});

/** Names and words of the stand-in world, which packages translate. */
const WORLD = [
  "Jacaré Esports",
  "Wednesday 10 February",
  "Menos Esports",
  "Diário da Moita",
  "Capivaras",
  "Boitatá",
  "Cup",
];
const ADDRESSES = [
  "#/news",
  "#/news/19",
  "#/news/11",
  "?news=none#/news",
  "?news=broken#/news",
  "#/more",
];

test("translates everything and fits longer text", async ({ page }) => {
  for (const address of ADDRESSES) {
    await openIn(page, "Pseudo", address);
    await expectNothingClipped(page);
  }
  for (const address of ADDRESSES.slice(3)) {
    await openIn(page, "Pseudo", address);
    await expectAllTranslated(page, WORLD);
  }
});

test("fits text at 200%", async ({ page }) => {
  for (const address of ADDRESSES) {
    await page.goto(`/${address}`);
    await page.evaluate(() => {
      document.documentElement.style.fontSize = "200%";
    });
    await expect(page.locator("h1")).toBeVisible();
    await expectNothingClipped(page);
  }
});
