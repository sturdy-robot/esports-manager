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

const NAV = { name: "Main" };
const width = (page: Page) => page.viewportSize()?.width ?? 0;
const isCompact = (page: Page) => width(page) < 640;

test.beforeEach(async ({ page }) => {
  await page.goto("/#gallery/shell/home");
  await expect(page.getByRole("heading", { level: 1, name: "Home" })).toBeVisible();
});

for (const colorScheme of ["dark", "light"] as const) {
  test(`the bars are accessible in the ${colorScheme} theme`, async ({ page }) => {
    await page.emulateMedia({ colorScheme });
    await expect(page.locator("html")).toHaveAttribute("data-theme", colorScheme);
    await expectAccessible(page);
    await expectTouchSized(page);
    await expectNothingClipped(page);
  });
}

test("a place opens its page, marks itself and moves the focus to the title", async ({ page }) => {
  const bars = page.getByRole("navigation", NAV);
  await bars.getByRole("link", { name: "Squad" }).press("Enter");
  await expect(page.getByRole("heading", { level: 1, name: "Squad" })).toBeFocused();
  await expect(bars.locator("[aria-current=page]")).toHaveText("Squad");
  await page.goBack();
  await expect(page.getByRole("heading", { level: 1, name: "Home" })).toBeFocused();
});

test("the top bar shows the logo of the team", async ({ page }) => {
  const logo = page.getByRole("banner").locator("img");
  await expect(logo).toBeVisible();
  const size = await logo.evaluate((image: HTMLImageElement) => image.naturalWidth);
  expect(size).toBeGreaterThan(0);
});

test("a small window has five places and its main button above them", async ({ page }) => {
  test.skip(!isCompact(page), "the window is wide");
  const places = page.getByRole("navigation", NAV).getByRole("link");
  await expect(places).toHaveText(["Home", "Squad", "Practice", "Matches", "More"]);
  const button = await page.getByRole("button", { name: "Continue" }).boundingBox();
  const bar = await page.getByRole("navigation", NAV).boundingBox();
  expect(button?.width).toBeGreaterThan(width(page) * 0.9);
  expect((button?.y ?? 0) + (button?.height ?? 0)).toBeLessThanOrEqual(bar?.y ?? 0);
});

test("a wide window has every place", async ({ page }) => {
  test.skip(isCompact(page), "the window is small");
  const bars = page.getByRole("navigation", NAV);
  await expect(bars.getByRole("link")).toHaveCount(15);
  await expect(bars.getByRole("link", { name: /Inbox.*3.*need you/ })).toBeVisible();
  await expect(bars.getByRole("list", { name: "Market" }).getByRole("link")).toHaveCount(2);
});

test("help and settings stay in view while the other places scroll", async ({ page }) => {
  test.skip(isCompact(page), "the window is small");
  await page.setViewportSize({ width: width(page), height: 412 });
  const bars = page.getByRole("navigation", NAV);
  await expect(bars.getByRole("link", { name: "Settings" })).toBeInViewport({ ratio: 1 });
  await expect(bars.getByRole("link", { name: "Champions" })).not.toBeInViewport();
  await bars.getByRole("link", { name: "Champions" }).focus();
  await expect(bars.getByRole("link", { name: "Champions" })).toBeInViewport({ ratio: 1 });
  await expect(bars.getByRole("link", { name: "Settings" })).toBeInViewport({ ratio: 1 });
});

test("the sidebar collapses to icons that keep their names", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.getByRole("button", { name: "Collapse the sidebar" }).click();
  const squad = page.getByRole("navigation", NAV).getByRole("link", { name: "Squad" });
  await page.getByRole("link", { name: "News" }).first().focus();
  await page.keyboard.press("Tab");
  await expect(squad).toBeFocused();
  await expect(page.getByRole("tooltip")).toHaveText("Squad");
  await page.keyboard.press("Escape");
  await expect(page.getByRole("tooltip")).toBeHidden();
  await expectAccessible(page);
  await expectTouchSized(page);
  await page.getByRole("button", { name: "Expand the sidebar" }).click();
  await expect(squad.getByText("Squad")).toBeVisible();
});

test("the bars never cover what has the focus", async ({ page }) => {
  const links = page.getByRole("main").getByRole("link");
  await links.last().focus();
  await expect(links.last()).toBeInViewport({ ratio: 1 });
  const link = await links.last().boundingBox();
  const main = await page.getByRole("main").boundingBox();
  expect((link?.y ?? 0) + (link?.height ?? 0)).toBeLessThanOrEqual(
    (main?.y ?? 0) + (main?.height ?? 0),
  );
});

test("a new page starts at its top", async ({ page }) => {
  await page.getByRole("main").getByRole("link").last().click();
  await expect(page.getByRole("heading", { level: 1, name: "News" })).toBeInViewport({ ratio: 1 });
});

test("a very low window scrolls as a whole", async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 256 });
  const bottom = page.getByRole("navigation", NAV);
  await expect(bottom).not.toBeInViewport();
  await bottom.scrollIntoViewIfNeeded();
  await expect(bottom).toBeInViewport();
  await expectNothingClipped(page);
});

test("with very large text in a small window, the bars scroll away too", async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 568 });
  const bottom = page.getByRole("navigation", NAV);
  await expect(bottom).toBeInViewport();
  await page.addStyleTag({ content: "html { font-size: 200%; }" });
  await expect(bottom).not.toBeInViewport();
  await bottom.scrollIntoViewIfNeeded();
  await expect(bottom).toBeInViewport();
});

test("fits text at 200%, with fewer words in the bars", async ({ page }) => {
  await page.addStyleTag({ content: "html { font-size: 200%; }" });
  const words = page
    .getByRole("navigation", NAV)
    .locator("a > span:not(.sr-only):not([aria-hidden])")
    .filter({ hasText: /\p{Letter}/u });
  const places = ["Home", "Squad", "Practice", "Matches", "More"];
  // 1280 pixels have room for the sidebar's icons, and 863 for the bottom bar's words.
  const expected = width(page) >= 1280 ? [] : width(page) >= 800 ? places : ["Home"];
  await expect(words).toHaveText(expected);
  await expectNothingClipped(page);
  await expectTouchSized(page);
});

test("everything is translated and longer words fit", async ({ page }) => {
  await page.goto("/?pseudo#gallery/shell/home");
  await expect(page.getByRole("heading", { level: 1 })).toContainText("~");
  await expectAllTranslated(page, ["Jacaré Esports"]);
  await expectNothingClipped(page);
});
