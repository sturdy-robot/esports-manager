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
const title = (page: Page, name: RegExp) => page.getByRole("heading", { level: 1, name });
const card = (page: Page, name: string | RegExp) => page.getByRole("region", { name });

/** The names that come from the world, not from the game's own texts. */
const WORLD = [
  "Jacaré Esports",
  "Lagoon League",
  "Tijolo",
  "Pavio",
  "Pipa",
  "Roamer",
  "Bento",
  "Zeca",
  "Boitatá",
  "Café Preto",
  "Capivara Esports",
  "Chaleira",
  "Garoa",
  "Pipoca",
  "Trovoada",
  "Playoffs",
  "Play-in",
  // Only names, in the top bar.
  "\u2068Playoffs\u2069,",
  // Only a date, which the pseudo-language leaves alone.
  "Wednesday 10 February",
  "Saturday 6 February",
  "Monday 1 March",
  "Saturday 20 February",
  "Sunday 21 February",
  "Sunday 28 February",
  "Monday 8 February",
  "Saturday 13 February",
];

async function expectGood(page: Page): Promise<void> {
  await expectAccessible(page);
  await expectTouchSized(page);
  await expectNothingClipped(page);
}

const PAGES = [
  ["Home on a match day", "/#/home", /10 February/],
  ["Home on an ordinary day", "/?day=free#/home", /8 February/],
  ["Home after today's match", "/?day=played#/home", /10 February/],
  ["Home on the first day", "/?day=first#/home", /11 January/],
  ["Home without a match ahead", "/?day=over#/home", /1 March/],
  ["the page before a match", "/#/match", /Today/],
  ["the page after a match", "/?day=played#/match", /You won/],
  ["Home in the playoffs", "/?day=playoffs#/home", /21 February/],
  ["the page after a final", "/?day=title#/match", /You won/],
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

// spec: LOOP-001
// spec: MTCH-007
test("a career goes from a match to its result, and on to the next one", async ({ page }) => {
  await page.goto("/#/home");
  await expect(card(page, "Next match")).toContainText(/Garoa.*6.*Today/s);
  await expect(page.getByRole("banner")).toContainText(/1.st.*Lagoon League/s);
  await button(page, "Play match").click();

  await expect(title(page, /Jacaré Esports.*against.*Garoa.*Today/)).toBeFocused();
  await button(page, "Play").click();

  await expect(title(page, /You won!/)).toBeFocused();
  await expect(page.getByText(/Jacaré Esports.*1.*Garoa.*0/).first()).toBeAttached();
  await expect(card(page, "What changed")).toContainText(/Still.*1.st.*4.*won and.*1.*lost/s);
  await expect(card(page, /Match day .5., today/).getByRole("listitem")).toHaveCount(4);
  await button(page, "Back to Home").click();

  await expect(title(page, /10 February/)).toBeFocused();
  await expect(card(page, "Next match")).toContainText(/Pipoca/);
  await button(page, "Continue").click();
  await expect(title(page, /13 February/)).toBeVisible();
  await expect(button(page, "Play match")).toBeVisible();
});

// spec: COMP-018
test("a playoff match has its name, and its result says what comes next", async ({ page }) => {
  await page.goto("/?day=semifinal#/home");
  await expect(card(page, "Next match")).toContainText(/Semifinal.*Playoffs/);
  await expect(page.getByRole("banner")).toContainText(/Playoffs.*Lagoon League/);
  await button(page, "Play match").click();
  await expect(page.getByRole("banner")).toContainText(/Semifinal.*Best of .5/);
  await button(page, "Play").click();
  await expect(title(page, /You lost/)).toBeVisible();
  await expect(card(page, "What changed")).toContainText(/Lower round .2.* is next.*21 February/);
  await expect(card(page, /^Playoffs/).getByRole("listitem")).toHaveCount(3);
});

// spec: COMP-015
test("a tie needs one more game on the same day", async ({ page }) => {
  await page.goto("/?day=tie#/home");
  await button(page, "Play match").click();
  await expect(page.getByRole("banner")).toContainText(/Match day .6.*Best of .1/);
  await button(page, "Play").click();

  // The first result stays until the user has seen it.
  await expect(title(page, /You won!/)).toBeFocused();
  await expect(card(page, "What changed")).toContainText(
    /One more game today.*level with .Capivara Esports/,
  );
  await expectGood(page);
  await button(page, "Back to Home").click();

  await expect(card(page, "Next match")).toContainText(/Deciding game.*Capivara Esports/);
  await button(page, "Play match").click();
  await expect(title(page, /Jacaré Esports.*against.*Capivara Esports/)).toBeFocused();
  await expect(page.getByRole("banner")).toContainText("Deciding game");
  await button(page, "Play").click();

  await expect(title(page, /You won!/)).toBeFocused();
  // The day's first match already said how the place changed.
  await expect(card(page, "What changed")).toHaveText(/^What changed.?.?1.?st/);
  await expect(card(page, "What changed")).not.toContainText("One more game");
  const deciding = card(page, /^Match day/)
    .getByRole("listitem")
    .last();
  await expect(deciding).toHaveText(/Jacaré Esports.*1.*0.*Capivara Esports.*Deciding game/);
  await button(page, "Back to Home").click();
  await expect(button(page, "Continue")).toBeVisible();
});

// spec: COMP-018
test("the winner of the final is the champion", async ({ page }) => {
  await page.goto("/?day=title#/match");
  await expect(card(page, "What changed")).toContainText("You are the champions!");
});

test("the keyboard stays on the button when time moves", async ({ page }) => {
  await page.goto("/?day=free#/squad");
  await button(page, "Continue").press("Enter");
  await expect(button(page, "Play match")).toBeFocused();
  await expect(page.getByRole("banner").getByText(/10 February/)).toHaveAttribute(
    "aria-live",
    "polite",
  );
});

test("without a match ahead, time stops on Monday", async ({ page }) => {
  await page.goto("/?day=over#/home");
  await expect(card(page, "Next match")).toContainText("No match ahead");
  await button(page, "Continue").click();
  await expect(title(page, /8 March/)).toBeVisible();
});

test("before the first match, no team has a place", async ({ page }) => {
  await page.goto("/?day=first#/home");
  await expect(card(page, "Next match")).toContainText("Boitatá");
  await expect(page.getByRole("banner")).not.toContainText("Lagoon League");
  await expect(card(page, /Match day/)).toHaveCount(0);
});

test("a day after a match shows its results", async ({ page }) => {
  await page.goto("/?day=free#/home");
  await expect(card(page, /Match day .4/).getByRole("listitem")).toHaveCount(4);
  await page.getByRole("link", { name: "Lagoon League" }).last().click();
  await expect(title(page, /Lagoon League/)).toBeFocused();
});

// spec: PLYR-003
test("the other team's players are ranges", async ({ page }) => {
  await page.goto("/#/match");
  const rivals = card(page, /What you know about .Garoa/);
  await expect(rivals).toContainText(/Bento.*Top.*74.*78/s);
  await expect(rivals.locator("img").filter({ visible: true })).toHaveCount(1);
  await expect(card(page, "Starters")).toContainText(/Pavio.*Mid.*91/s);
});

test("a wide window shows both teams of the next match", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await page.goto("/#/home");
  await expect(card(page, "Next match").getByText("Jacaré Esports")).toBeVisible();
  await expect(card(page, "Next match").getByText("Garoa")).toBeVisible();
});

test("the user can leave before the match starts", async ({ page }) => {
  await page.goto("/#/match");
  await button(page, "Back to Home").click();
  await expect(title(page, /10 February/)).toBeFocused();
  await expect(button(page, "Play match")).toBeVisible();
});

test("a result is still there after a restart, and can't be played again", async ({ page }) => {
  await page.goto("/?day=played#/match");
  await expect(title(page, /You won!/)).toBeVisible();
  await expect(button(page, "Play")).toHaveCount(0);
});

test("without a match today, its address opens Home", async ({ page }) => {
  await page.goto("/?day=free#/match");
  await expect(page).toHaveURL(/#\/home$/);
  await expect(title(page, /8 February/)).toBeVisible();
});

for (const [problem, help] of [
  ["full", /The disk is full/],
  ["refused", /can write in its data folder/],
  ["damaged", /This save is damaged.*no such table/],
] as const) {
  test(`time that doesn't move says why: ${problem}`, async ({ page }) => {
    await page.goto(`/?day=free&move=${problem}#/home`);
    await button(page, "Continue").click();
    const alert = page.getByRole("alert");
    await expect(alert).toContainText("The game couldn't save the next day.");
    await expect(alert).toContainText(help);
    await expect(title(page, /8 February/)).toBeVisible();
    await expectGood(page);
    await button(page, "Try again").click();
    await expect(title(page, /10 February/)).toBeFocused();
    await expect(alert).toBeHidden();
  });
}

test("a match that isn't kept can be played again", async ({ page }) => {
  await page.goto("/?move=full#/match");
  await button(page, "Play").click();
  await expect(page.getByRole("alert")).toContainText(/The disk is full/);
  await expectNothingClipped(page);
  await button(page, "Try again").click();
  await expect(title(page, /You won!/)).toBeVisible();
});

test("matches that can't be read say so", async ({ page }) => {
  await page.goto("/?matches=broken#/home");
  await expect(card(page, "Next match").getByRole("alert")).toContainText("couldn't read");
  await page.goto("/?matches=broken#/match");
  await expect(page.getByRole("alert")).toContainText("couldn't read your matches");
  await expectAccessible(page);
});

test("a table or a squad that can't be read says so", async ({ page }) => {
  await page.goto("/?tournaments=broken&squad=broken#/home");
  await expect(card(page, "Standings").getByRole("alert")).toBeVisible();
  await expect(card(page, "Starters").getByRole("alert")).toBeVisible();
});

test("a team without a league or players still has a Home", async ({ page }) => {
  await page.goto("/?career=free-agent&matches=none&squad=empty#/home");
  await expect(card(page, "Next match")).toContainText("No match ahead");
  await expect(card(page, "Starters")).toContainText("No players yet");
  await expect(card(page, "Standings")).toHaveCount(0);
});

const ADDRESSES = [
  "#/home",
  "?day=free#/home",
  "?day=playoffs#/home",
  "?day=over#/home",
  "#/match",
  "?day=played#/match",
  "?day=title#/match",
];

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

test("places and days are written as people do in Portuguese", async ({ page }) => {
  await openIn(page, "Português", "#/match");
  await button(page, "Jogar").click();
  await expect(title(page, /Vitória!/)).toBeVisible();
  await expect(card(page, "O que mudou")).toContainText(
    /Ainda em.*1.º.*4.*vitórias.* e .*1.*derrota/s,
  );
  await expectNothingClipped(page);
});
