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

const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });
const title = (page: Page, name: string | RegExp) => page.getByRole("heading", { name });
const tile = (page: Page, name: string) => page.getByRole("article").getByText(name);
const isCompact = (page: Page) => (page.viewportSize()?.width ?? 0) < 900;

/** In a small window, a message has its own page. */
async function openMessage(page: Page, name: RegExp): Promise<void> {
  await page.getByRole("main").getByRole("link", { name }).click();
}

async function expectGood(page: Page): Promise<void> {
  await expectAccessible(page);
  await expectTouchSized(page);
  await expectNothingClipped(page);
}

const PAGES = [
  ["the inbox", "/?inbox=many#/inbox", /^Inbox$/],
  ["a message", "/?inbox=many#/inbox/3", /Pavio.*wants to talk/],
  ["an answered message", "/?inbox=many#/inbox/2", /Pavio.*feels heard/],
  ["an empty inbox", "/#/inbox", /^Inbox$/],
  ["an inbox that can't open", "/?inbox=broken#/inbox", /^Inbox$/],
  ["Home with messages", "/?inbox=many#/home", /^Needs you$/],
] as const;

for (const colorScheme of ["dark", "light"] as const) {
  for (const [name, address, heading] of PAGES) {
    test(`${name} is accessible in the ${colorScheme} theme`, async ({ page }) => {
      await page.emulateMedia({ colorScheme });
      await page.goto(address);
      await expect(title(page, heading)).toBeVisible();
      await expectGood(page);
    });
  }
}

test("a message says what the user needs to answer it", async ({ page }) => {
  await page.goto("/?inbox=many#/inbox");
  const main = page.getByRole("main");
  await expect(main.getByRole("region", { name: "Answer today" }).getByRole("link")).toHaveCount(2);
  await expect(main.getByRole("region", { name: /Friday/ }).getByRole("link")).toHaveCount(1);
  await openMessage(page, /Tijolo/);
  await expect(title(page, /Tijolo.*wants to talk/)).toBeFocused();
  const message = page.getByRole("article");
  await expect(message).toContainText(/We beat .*Boitatá.*! It still hasn't sunk in/);
  await expect(message).toContainText(/You don't know .*Tijolo.* well yet/);
  await expect(message).toContainText("Trusts you a little.");
  await expect(message).toContainText(/If you don't answer, .*Tijolo.* will feel ignored/);
});

test("a message shows what the user has learned about the player", async ({ page }) => {
  await page.goto("/?inbox=many#/inbox/3");
  await expect(page.getByRole("article")).toContainText("Hot-headed, hard-working");
  await expect(tile(page, "Low")).toBeVisible();
});

for (const [answer, outcome, you, trust] of [
  ["Listen", "feels much better", "You listened", "more"],
  ["Encourage", "feels heard", "You encouraged", "more"],
  ["Be direct", "isn't convinced", "You were direct", "less"],
  ["Demand more", "is upset with you", "You demanded more", "less"],
] as const) {
  test(`choosing ${answer} shows what came of it`, async ({ page }) => {
    await page.goto("/?inbox=many#/inbox/3");
    await button(page, answer).click();
    await expect(title(page, new RegExp(`Pavio.*${outcome}`))).toBeFocused();
    const message = page.getByRole("article");
    await expect(message).toContainText(you);
    await expect(message).toContainText(`Trusts you ${trust} than before`);
    await expect(message).toContainText(/2.*messages left/);
    await button(page, "Next message").click();
    await expect(title(page, /Tijolo.*wants to talk/)).toBeFocused();
  });
}

test("an answer to the first message stays in view", async ({ page }) => {
  test.skip(isCompact(page), "the list is alone there");
  await page.goto("/?inbox=many#/inbox");
  await button(page, "Encourage").click();
  await expect(title(page, /Pavio.*feels heard/)).toBeFocused();
  const others = page.getByRole("main").getByRole("link", { name: /wants to talk/ });
  await expect(others).toHaveCount(2);
});

test("the last answer leaves an empty inbox", async ({ page }) => {
  await page.goto("/?inbox=one#/inbox/5");
  await expect(page.getByRole("navigation")).toContainText("needs you");
  await button(page, "Listen").click();
  await expect(page.getByRole("article")).toContainText("No messages left.");
  await expect(button(page, "Next message")).toHaveCount(0);
  await expect(page.getByRole("navigation")).not.toContainText("needs you");
  await page.getByRole("navigation").getByRole("link", { name: "Inbox" }).click();
  await expect(page.getByRole("main")).toContainText("Nobody needs you today");
  await page.getByRole("tab", { name: "Answered" }).click();
  await expect(page.getByRole("main")).toContainText(/Pipa.*Listened.*Felt much better/s);
});

test("the answered messages say what came of each", async ({ page }) => {
  await page.goto("/?inbox=many#/inbox");
  await page.getByRole("tab", { name: "Answered" }).click();
  // The table measures its own space, so only one of these is there.
  const table = page.getByRole("table", { name: "Answered" });
  const list = page.getByRole("list", { name: "Answered" });
  const rows = table.getByRole("row").or(list.getByRole("listitem"));
  await expect(rows.filter({ hasText: "Pavio" })).toContainText(/Listened/);
  await expect(rows.filter({ hasText: "Pavio" })).toContainText("Felt heard");
  await expect(rows.filter({ hasText: "Tijolo" })).toContainText("No answer");
  await expect(rows.filter({ hasText: "Tijolo" })).toContainText("Felt ignored");
  await expectGood(page);
});

// spec: PRES-018
test("a talk about trash talk is with the answered ones", async ({ page }) => {
  await page.goto("/?inbox=talked#/inbox/4");
  const message = page.getByRole("article");
  await expect(message).toContainText("you believe in my level");
  await expectGood(page);
  await page.goto("/?inbox=talked#/inbox");
  await page.getByRole("tab", { name: "Answered" }).click();
  await expect(page.getByRole("main")).toContainText(/Pavio.*Trash talk from .*Garoa/s);
});

test("nothing answered yet says so", async ({ page }) => {
  await page.goto("/#/inbox");
  await page.getByRole("tab", { name: "Answered" }).click();
  await expect(page.getByRole("main")).toContainText("No answers yet");
});

test("a small window goes back from a message to the list", async ({ page }) => {
  test.skip(!isCompact(page), "both are in view there");
  await page.goto("/?inbox=many#/inbox");
  await expect(page.getByRole("article")).toHaveCount(0);
  await openMessage(page, /Pipa/);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(/Pipa.*wants to talk/);
  await page.getByRole("main").getByRole("link", { name: "Inbox" }).click();
  await expect(title(page, /^Inbox$/)).toBeFocused();
});

test("the address of a message that isn't there shows the inbox", async ({ page }) => {
  await page.goto("/?inbox=one#/inbox/99");
  await expect(title(page, /^Inbox$/)).toBeVisible();
  await expect(
    page.getByRole("main").getByRole("link", { name: /Pipa.*wants to talk/ }),
  ).toBeVisible();
});

test("an answer that isn't kept can be given again", async ({ page }) => {
  await page.goto("/?inbox=unsaved#/inbox/3");
  await button(page, "Listen").click();
  await expect(page.getByRole("alert")).toContainText("couldn't save your answer");
  await button(page, "Try again").click();
  await expect(title(page, /Pavio.*feels much better/)).toBeVisible();
});

// spec: NEWS-002
test("a new message shows on Home and in the bars", async ({ page }) => {
  await page.goto("/?inbox=soon&day=free#/home");
  await expect(title(page, "Needs you")).toHaveCount(0);
  await button(page, "Continue").click();
  await expect(title(page, "Needs you")).toBeVisible();
  await expect(page.getByRole("banner")).toContainText("One message needs you");
  await button(page, "Be direct").click();
  await expect(title(page, /Pipa.*isn't convinced/)).toBeFocused();
});

// spec: NEWS-003
// spec: NEWS-004
// spec: NEWS-005
test("Continue shows today's messages, and asks once before it leaves them", async ({ page }) => {
  await page.goto("/?inbox=many&day=played#/squad");
  await button(page, "Continue").click();
  await expect(title(page, /Pavio.*wants to talk/)).toBeFocused();
  await page.getByRole("navigation").getByRole("link", { name: "Squad" }).click();

  await button(page, "Continue").click();
  const question = page.getByRole("alertdialog", { name: /Leave .*2.* messages unanswered/ });
  await expect(question).toContainText(/Pavio.* will feel ignored/);
  await expect(question).toContainText(/Tijolo.* will feel ignored/);
  await expect(question).not.toContainText("Pipa");
  await expect(question.getByRole("button", { name: "Answer them" })).toBeFocused();
  await expectGood(page);
  await question.getByRole("button", { name: "Answer them" }).click();
  await expect(title(page, /Pavio.*wants to talk/)).toBeVisible();

  await button(page, "Continue").click();
  await question.getByRole("button", { name: "Continue" }).click();
  await expect(title(page, /Pavio.*feels ignored/)).toBeVisible();
  await expect(page.getByRole("article")).toContainText("You didn't answer");
  await expect(page.getByRole("article")).toContainText("One message left.");
  await expect(page.getByRole("banner")).toContainText("13 February");
});

test("Escape leaves the question without an answer", async ({ page }) => {
  await page.goto("/?inbox=due&day=played#/inbox");
  await button(page, "Continue").click();
  await expect(page.getByRole("alertdialog")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("alertdialog")).toHaveCount(0);
  await expect(button(page, "Continue")).toBeFocused();
});

// spec: NEWS-006
test("a message with a later last day doesn't stop time", async ({ page }) => {
  await page.goto("/?inbox=one&day=free#/home");
  await button(page, "Continue").click();
  await expect(title(page, /10 February/)).toBeVisible();
});

test("an inbox that can't open can be tried again", async ({ page }) => {
  await page.goto("/?inbox=broken#/inbox");
  await expect(page.getByRole("alert")).toContainText("The inbox couldn't open");
  await expect(button(page, "Try again")).toBeVisible();
});

const WORLD = [
  "Jacaré Esports",
  "Lagoon League",
  "Pavio",
  "Tijolo",
  "Pipa",
  "Garoa",
  "Boitatá",
  "Wednesday 10 February",
];

const ADDRESSES = ["?inbox=many#/inbox", "?inbox=many#/inbox/2", "?inbox=many#/inbox/3"];

test("translates everything and fits longer text", async ({ page }) => {
  for (const address of ADDRESSES) {
    await openIn(page, "Pseudo", address);
    await expectAllTranslated(page, WORLD);
    await expectNothingClipped(page);
  }
});

test("fits text at 200%", async ({ page }) => {
  for (const address of ADDRESSES) {
    await page.goto(`/${address}`);
    await expect(page.locator("h1")).toBeVisible();
    await page.addStyleTag({ content: "html { font-size: 200%; }" });
    await expectNothingClipped(page);
  }
});

test("a talk in Portuguese never guesses how to refer to the player", async ({ page }) => {
  await openIn(page, "Português", "?inbox=many#/inbox/3");
  await expect(page.getByRole("article")).toContainText("Tem cabeça quente e trabalha duro");
  await button(page, "Ouvir").click();
  await expect(title(page, /Pavio.*está muito melhor/)).toBeVisible();
  await expectNothingClipped(page);
});
