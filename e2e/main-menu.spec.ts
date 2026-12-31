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

test.beforeEach(async ({ page }) => {
  await page.goto("/");
  await expect(page.getByText(/1\.2\.3/)).toBeVisible();
});

const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });

test("has the logo, the buttons in order and the version, and is accessible", async ({ page }) => {
  await expect(page.getByRole("heading", { name: "eSports Manager" })).toBeVisible();
  await expect(page.getByRole("navigation", { name: "Main menu" }).getByRole("button")).toHaveText([
    "Resume",
    "New game",
    "Load game",
    "World Editor",
    "Settings",
    "Quit",
  ]);
  await expect(page.getByText("Version")).toBeVisible();
  await expectAccessible(page);
  await expectTouchSized(page);
  await expectNothingClipped(page);
});

test("resumes the career in progress", async ({ page }) => {
  await button(page, "Resume").press("Enter");
  await expect(page.getByRole("heading", { level: 1, name: "Squad" })).toBeFocused();
});

test("outside a career there is nothing to resume", async ({ page }) => {
  await page.goto("/?career=none#/squad");
  await expect(button(page, "Settings")).toBeVisible();
  await expect(button(page, "Resume")).toBeHidden();
});

// spec: GAME-011
test("a career that can't be read says so, and can be tried again", async ({ page }) => {
  await page.goto("/?career=broken#/squad");
  await expect(page.getByRole("alert")).toContainText("Your career couldn't be read.");
  await expect(button(page, "Resume")).toBeHidden();
  await expect(button(page, "Settings")).toBeVisible();
  await expectAccessible(page);
  await expectTouchSized(page);
  await page.evaluate(() => window.history.replaceState(null, "", "/#/"));
  await button(page, "Try again").click();
  await expect(button(page, "Resume")).toBeVisible();
  await expect(page.getByRole("alert")).toBeHidden();
});

test("a button that can't work yet says why", async ({ page }) => {
  await expect(button(page, "Load game")).toHaveAccessibleDescription("No saves yet");
  await expect(button(page, "World Editor")).toHaveAccessibleDescription("Coming soon");
  await button(page, "Discord, coming soon").focus();
  await expect(page.getByRole("tooltip", { name: "Discord, coming soon" })).toBeVisible();
});

test("GitHub opens in the browser", async ({ page }) => {
  await button(page, "GitHub").click();
  await expect.poll(() => page.evaluate(() => sessionStorage.getItem("opened"))).toBe("github");
});

test("says so when the browser doesn't open", async ({ page }) => {
  await page.goto("/?browser=none");
  await button(page, "GitHub").click();
  await expect(page.getByRole("alert")).toContainText("https://example.org/game");
  await expectAccessible(page);
  await expectNothingClipped(page);
});

test("Quit closes the window", async ({ page }) => {
  await button(page, "Quit").click();
  await expect.poll(() => page.evaluate(() => sessionStorage.getItem("closed"))).toBe("main");
});

test("a phone has no Quit", async ({ page }) => {
  await page.goto("/?quit=none");
  await expect(button(page, "Settings")).toBeVisible();
  await expect(button(page, "Quit")).toBeHidden();
});

test("has only translated text", async ({ page }) => {
  await button(page, "Settings").click();
  await page.getByRole("combobox").click();
  await page.getByRole("option", { name: "Pseudo" }).click();
  await page.goto("/#/");
  await expectAllTranslated(page, []);
});

test("fits text at 200%", async ({ page }) => {
  await page.addStyleTag({ content: "html { font-size: 200%; }" });
  await expectNothingClipped(page);
});
