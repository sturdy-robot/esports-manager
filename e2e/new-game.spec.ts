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

const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });
const card = (page: Page, name: RegExp) => page.getByRole("radio", { name });
const title = (page: Page, name: string) => page.getByRole("heading", { level: 1, name });

async function expectGood(page: Page): Promise<void> {
  await expectAccessible(page);
  await expectTouchSized(page);
  await expectNothingClipped(page);
}

async function createCoach(page: Page): Promise<void> {
  await page.getByRole("textbox", { name: "Name" }).fill("Rafa Moraes");
  await page.getByRole("radio", { name: "She", exact: true }).click();
  await page.getByRole("combobox", { name: "Nationality" }).fill("braz");
  await page.getByRole("option", { name: "Brazil" }).click();
}

/** Goes to a step with what the page offers first. */
async function goTo(page: Page, step: "coach" | "team" | "start"): Promise<void> {
  await button(page, "Next").click();
  if (step !== "coach") {
    await createCoach(page);
    await button(page, "Next").click();
  }
  if (step === "start") {
    await button(page, "Next").click();
  }
}

test.beforeEach(async ({ page }) => {
  await page.goto("/?career=none");
  await button(page, "New game").click();
  await expect(title(page, "Which world?")).toBeFocused();
});

test("a new coach goes from the main menu to their first day", async ({ page }) => {
  await expect(card(page, /Base world/)).toBeChecked();
  await expect(card(page, /2\W+leagues\W+3\W+teams/)).toBeVisible();
  await expectGood(page);
  await button(page, "Next").click();

  await expect(title(page, "Who are you?")).toBeFocused();
  await card(page, /^Black bob with a fringe/).click();
  await createCoach(page);
  await card(page, /^Chess coach/).click();
  await expectGood(page);
  await button(page, "Next").click();

  await expect(title(page, "Which team?")).toBeFocused();
  await card(page, /^Garoa/).click();
  await expectGood(page);
  await button(page, "Next").click();

  await expect(title(page, "When do you start?")).toBeFocused();
  await expect(card(page, /Monday, 4 January 2027|Monday, January 4, 2027/)).toBeChecked();
  await card(page, /^Build the roster/).click();
  await expect(page.getByText(/Rafa Moraes\W+Chess coach/)).toBeVisible();
  await expectGood(page);
  await button(page, "Start").click();

  await expect(page.getByRole("heading", { level: 1, name: /February/ })).toBeFocused();
  const started = await page.evaluate(() => sessionStorage.getItem("started"));
  expect(JSON.parse(started ?? "")).toEqual({
    name: "Rafa Moraes",
    pronouns: "she",
    country: "BR",
    picture: { drawn: "picture:coach_2" },
    background: "background:chess",
    team: "team:garoa",
    start: "roster",
  });
});

test("a coach needs a name and a country", async ({ page }) => {
  await goTo(page, "coach");
  await expect(page.getByText("Write your name.")).toBeHidden();
  await button(page, "Next").click();
  await expect(page.getByText("Write your name.")).toBeVisible();
  await expect(page.getByText("Choose one.")).toBeVisible();
  await expect(page.getByText("Choose a country from the list.")).toBeVisible();
  await expectAccessible(page);
  await page.getByRole("textbox", { name: "Name" }).fill("a".repeat(41));
  await expect(page.getByText(/Write at most/)).toBeVisible();
  await createCoach(page);
  await button(page, "Next").click();
  await expect(title(page, "Which team?")).toBeVisible();
});

test("going back keeps what the user chose", async ({ page }) => {
  await goTo(page, "start");
  await page.getByRole("button", { name: /^Change: \W?Coach/ }).click();
  await expect(page.getByRole("textbox", { name: "Name" })).toHaveValue("Rafa Moraes");
  await expect(page.getByRole("radio", { name: "She", exact: true })).toBeChecked();
  await expect(page.getByRole("combobox", { name: "Nationality" })).toHaveValue("Brazil");
  await page.getByRole("button", { name: /World\W+done/ }).click();
  await expect(title(page, "Which world?")).toBeFocused();
  await button(page, "Back").click();
  await expect(button(page, "Settings")).toBeVisible();
});

// spec: PLYR-012
test("a country has its flag, and the United Kingdom finds its nations", async ({ page }) => {
  await goTo(page, "coach");
  const field = page.getByRole("combobox", { name: "Nationality" });
  await field.fill("united kingdom");
  await expect(page.getByRole("option")).toHaveCount(4);
  await expect(page.getByRole("listbox")).not.toContainText("United Kingdom");
  const wales = page.getByRole("option", { name: "Wales" });
  const flag = wales.locator("img");
  await expect(flag).toHaveJSProperty("complete", true);
  await expect(flag).not.toHaveJSProperty("naturalWidth", 0);
  await expectAccessible(page);
  await expectNothingClipped(page);
  await wales.click();
  await expect(field).toHaveValue("Wales");
  await field.fill("");
  await expect(page.getByRole("option")).toHaveCount(13);
});

// spec: PLYR-013
test("the players of a team have their pictures", async ({ page }) => {
  await goTo(page, "team");
  const panel = page.getByRole("region", { name: "Jacaré Esports" });
  // A phone has no room for the team's players.
  test.skip((page.viewportSize()?.width ?? 0) < 768);
  const picture = panel
    .locator("tr, li")
    .filter({ hasText: "Pavio", visible: true })
    .locator("img");
  await expect(picture).not.toHaveJSProperty("naturalWidth", 0);
});

// spec: PKGE-021
test("the game translates its own names and shows a mod's as they are", async ({ page }) => {
  await goTo(page, "coach");
  await expect(card(page, /^Former pro/)).toContainText("You played for years");
  await expect(card(page, /^Chess coach/)).toContainText("You taught openings at a school.");
  await createCoach(page);
  await button(page, "Next").click();
  await card(page, /^Oceania/).click();
  await expect(card(page, /^Canguru/)).toBeChecked();
});

// spec: PLYR-003
// spec: GAME-017
test("another team shows ranges", async ({ page }) => {
  await goTo(page, "team");
  // The analyst comes first, and sees narrow ranges.
  await expect(card(page, /^Jacaré Esports/)).toContainText(/80.*–.*82/);
  await button(page, "Back").click();
  await expect(card(page, /^Analyst/)).toContainText("3 points wide");
  await expect(card(page, /^Analyst/)).toContainText("less at firstComing soon");
  await card(page, /^Caster/).click();
  await button(page, "Next").click();
  await expect(card(page, /^Jacaré Esports/)).toContainText(/79.*–.*83/);
});

test("starting without a team waits for job offers", async ({ page }) => {
  await goTo(page, "team");
  const none = card(page, /^No team/);
  await expect(none).toContainText("Coming soon");
  // Playwright waits for an option that says it is unavailable.
  await none.click({ force: true });
  await expect(none).not.toBeChecked();
  await expect(card(page, /^Jacaré Esports/)).toBeChecked();
});

test("a full disk says so, and the user can try again", async ({ page }) => {
  await page.goto("/?career=none&start=full#/new");
  await goTo(page, "start");
  await button(page, "Start").click();
  await expect(page.getByRole("alert")).toContainText("The disk is full.");
  await expectGood(page);
  await button(page, "Try again").click();
  await expect(page.getByRole("heading", { level: 1, name: /February/ })).toBeVisible();
});

test("a world that can't be read doesn't trap the user", async ({ page }) => {
  await page.goto("/?career=none&offer=broken#/new");
  await expect(page.getByRole("alert")).toContainText("The game couldn't read its world.");
  await expectGood(page);
  await button(page, "Main menu").click();
  await expect(button(page, "Settings")).toBeVisible();
});

test("every text is translated and longer text fits", async ({ page }) => {
  await page.goto("/?career=none#/settings");
  await page.getByRole("combobox", { name: "Language" }).click();
  await page.getByRole("option", { name: "Pseudo" }).click();
  await page.evaluate(() => {
    window.location.hash = "#/new";
  });
  const next = page.locator("footer button").last();
  const fromPackage = [
    "GPL-3.0-or-later",
    "Chess coach",
    "You taught openings at a school.",
    "Oceania",
    "Jacaré Esports",
    "Garoa",
    "Tijolo",
    "Pavio",
    "Pipa",
    "Roamer",
  ];
  // The browser writes these.
  const dates = ["Monday, 4 January 2027", "Monday, 16 November 2026"];
  const check = async () => {
    await expectAllTranslated(page, [...fromPackage, ...dates]);
    await expectNothingClipped(page);
  };
  await expect(page.getByRole("radio").first()).toBeVisible();
  await check();
  await next.click();
  await page.getByRole("textbox").first().fill("Rafa");
  await page.getByRole("radiogroup").nth(1).getByRole("radio").first().click();
  await page.getByRole("combobox").fill("braz");
  await page.getByRole("option").first().click();
  await check();
  await next.click();
  await check();
  await next.click();
  await check();
});

test("text at 200% fits on every step", async ({ page }) => {
  await page.addStyleTag({ content: "html { font-size: 200%; }" });
  await expectNothingClipped(page);
  await button(page, "Next").click();
  await expectNothingClipped(page);
  await createCoach(page);
  await button(page, "Next").click();
  await expectNothingClipped(page);
  await button(page, "Next").click();
  await expectNothingClipped(page);
});
