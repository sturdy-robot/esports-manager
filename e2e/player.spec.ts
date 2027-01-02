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

const PAVIO = "#/players/player:pavio";
const ZECA = "#/players/player:zeca";

/** Words with the invisible marks that Fluent puts around each value. */
const said = (words: string, whole = false) => {
  const letters = [...words].map((letter) => letter.replace(/[()/.]/, "\\$&"));
  const text = letters.join("[\u2068\u2069]*");
  return new RegExp(whole ? `^[\u2068\u2069]*${text}[\u2068\u2069]*$` : text);
};

const title = (page: Page, name: string) =>
  page.getByRole("heading", { level: 1, name, exact: true });
const main = (page: Page) => page.getByRole("main");
const card = (page: Page, name: string) =>
  main(page).getByRole("region", { name: said(name, true) });
const tab = (page: Page, name: string | RegExp) => main(page).getByRole("tab", { name });
const TABS = ["Overview", "Skills", "Matches", "Talks"] as const;

async function expectGood(page: Page): Promise<void> {
  await expectAccessible(page);
  await expectTouchSized(page);
  await expectNothingClipped(page);
}

for (const colorScheme of ["dark", "light"] as const) {
  test(`every tab is accessible in the ${colorScheme} theme`, async ({ page }) => {
    await page.emulateMedia({ colorScheme });
    await page.goto(`/?inbox=many${PAVIO}`);
    for (const name of TABS) {
      await tab(page, name).click();
      await expect(tab(page, name)).toHaveAttribute("aria-selected", "true");
      await expectGood(page);
    }
  });

  test(`other states are accessible in the ${colorScheme} theme`, async ({ page }) => {
    await page.emulateMedia({ colorScheme });
    for (const [address, name] of [
      [ZECA, "Zeca"],
      ["#/players/player:faisca", "Faísca"],
      ["?player=new#/players/player:pavio", "Pavio"],
      ["#/players/player:nobody", "Player"],
      ["?player=broken#/players/player:pavio", "Player"],
    ] as const) {
      await page.goto(`/${address}`);
      await expect(title(page, name)).toBeVisible();
      await expectGood(page);
    }
  });
}

// spec: PLYR-014
test("the page has the full name of a player who has one, and the squad doesn't", async ({
  page,
}) => {
  await page.goto("/#/squad");
  await expect(main(page).getByRole("link", { name: "Pavio" })).toBeVisible();
  await expect(main(page)).not.toContainText("Paulo Viana");
  await main(page).getByRole("link", { name: "Pavio" }).click();
  await expect(title(page, "Pavio")).toBeFocused();
  await expect(main(page).getByText("Paulo Viana")).toBeVisible();
  await page.goto("/#/players/player:tijolo");
  await expect(title(page, "Tijolo")).toBeVisible();
  await expect(main(page)).not.toContainText("Paulo Viana");
});

// spec: PLYR-002
test("personality is words, for any player", async ({ page }) => {
  await page.goto(`/${PAVIO}`);
  const personality = card(page, "Personality");
  await expect(personality).toContainText(said("Hot-headed, hard-working. Trusts you a little."));
  await expect(personality).not.toContainText(/\d/);
  // Nobody has talked to someone of another team.
  await page.goto(`/${ZECA}`);
  await expect(personality).toContainText(/You don't know .*Zeca.* well yet/);
  await expect(personality).not.toContainText(/\d|[Tt]rust/);
});

test("the overview says how a player is, and leads to the rest", async ({ page }) => {
  await page.goto(`/${PAVIO}`);
  await expect(main(page)).toContainText(said("Portuguese (native), English (basic)"));
  await expect(main(page)).toContainText("Brazil");
  await expect(card(page, "Right now")).toContainText(/Morale.*Very low.*Form.*Good/s);
  await expect(card(page, "Best skills")).toContainText(/Reflexes.*95.*Accuracy.*93/s);
  const last = card(page, "Last matches");
  await expect(last).toContainText("Garoa");
  await expect(last).not.toContainText("Boitatá");
  await last.getByRole("button", { name: "All matches" }).click();
  await expect(tab(page, "Matches")).toBeFocused();
  await expect(card(page, "All matches")).toContainText("Boitatá");
});

// spec: PLYR-008
test("a good match in a defeat shows both", async ({ page }) => {
  await page.goto(`/${PAVIO}`);
  await tab(page, "Matches").click();
  const match = card(page, "All matches")
    .locator("tr, li")
    .filter({ hasText: "Garoa", visible: true });
  await expect(match).toContainText("Awesome");
  await expect(match).toContainText(said("21 kills, 7 deaths, 15 assists"));
  await expect(match.getByRole("img", { name: "Lost" })).toBeVisible();
});

// spec: PLYR-003
test("another team's player has ranges, and nothing that only their coach knows", async ({
  page,
}) => {
  await page.goto(`/${ZECA}`);
  await expect(main(page)).toContainText(said("81–85"));
  await expect(card(page, "Right now")).not.toContainText("Morale");
  await expect(tab(page, "Talks")).toHaveCount(0);
  await tab(page, "Skills").click();
  await expect(card(page, "MOBA skills")).toContainText(said("93–97"));
});

test("the keyboard goes through the tabs and the team", async ({ page }) => {
  await page.goto(`/${PAVIO}`);
  await tab(page, "Overview").focus();
  await page.keyboard.press("ArrowRight");
  await expect(tab(page, "Skills")).toBeFocused();
  await expect(card(page, "MOBA skills")).toBeVisible();
  const others = page.getByRole("navigation", { name: "Other players of the team" });
  await others.getByRole("link", { name: said("Next: Pipa") }).click();
  await expect(title(page, "Pipa")).toBeFocused();
  await others.getByRole("link", { name: said("Previous: Pavio") }).click();
  await expect(title(page, "Pavio")).toBeFocused();
});

test("the user answers a player on their page", async ({ page }) => {
  await page.goto(`/?inbox=many${PAVIO}`);
  await tab(page, /Talks/).click();
  await expect(card(page, "Earlier talks")).toContainText("Listened");
  const talk = card(page, "Pavio wants to talk");
  await expect(talk).toContainText("Answer today");
  await talk.getByRole("button", { name: "Listen" }).click();
  await expect(page.getByRole("heading", { name: /Pavio.* feels much better/ })).toBeFocused();
});

test("a player who hasn't played or talked says so", async ({ page }) => {
  await page.goto("/#/players/player:pipa");
  await expect(card(page, "Right now")).toContainText(/Form.*No matches yet/s);
  await tab(page, "Matches").click();
  await expect(main(page)).toContainText(/The matches that .*Pipa.* plays will be here/);
  await tab(page, "Talks").click();
  await expect(card(page, "Earlier talks")).toContainText("No talks yet");
});

test("an unknown player and a damaged save say what to do", async ({ page }) => {
  await page.goto("/#/players/player:nobody");
  await expect(main(page)).toContainText("This player isn't here");
  await main(page).getByRole("link", { name: "Squad" }).click();
  await expect(title(page, "Squad")).toBeFocused();
  await page.goto("/?player=broken#/players/player:pavio");
  await expect(page.getByRole("alert").getByRole("button", { name: "Try again" })).toBeVisible();
});

test("names lead to the page from the match, the news, Home and the inbox", async ({ page }) => {
  const follow = async (address: string, name: string) => {
    await page.goto(`/${address}`);
    await main(page)
      .getByRole("link", { name: said(name, true) })
      .first()
      .click();
    await expect(title(page, name)).toBeFocused();
  };
  await follow("#/home", "Tijolo");
  await follow("?inbox=one#/home", "Pipa");
  await follow("#/match", "Zeca");
  await follow("#/news/19", "Brasa");
  await follow("#/news/11", "Pavio");
  await follow("?inbox=due#/inbox/3", "Pavio");
  // Someone of another team leads back to where the user was.
  await page.goto("/#/news/19");
  await main(page).getByRole("link", { name: "Brasa", exact: true }).click();
  await main(page).getByRole("button", { name: "Back" }).click();
  await expect(title(page, "Capivaras win match 19")).toBeFocused();
});

test("the squad is the current place for its own players only", async ({ page }) => {
  await page.goto(`/${PAVIO}`);
  const squad = page.getByRole("navigation", { name: "Main" }).getByRole("link", { name: "Squad" });
  await expect(squad).toHaveAttribute("aria-current", "page");
  await page.goto(`/${ZECA}`);
  await expect(title(page, "Zeca")).toBeVisible();
  await expect(squad).not.toHaveAttribute("aria-current", "page");
});

/** Names and words of the stand-in world, which packages translate. */
const WORLD = [
  "Jacaré Esports",
  "Wednesday 10 February",
  "Pavio",
  "Paulo Viana",
  "Zeca",
  "Roamer",
  "Tijolo",
  "Pipa",
  "Bento",
  "Brazil",
  "South Korea",
  "Garoa",
  "Capivara Esports",
  "Café Preto",
  "Boitatá",
  "Sat 6 Feb",
  "Sat 30 Jan",
  "Sat 23 Jan",
  "Sat 16 Jan",
];

for (const [name, address] of [
  ["a player of the team", `?inbox=many${PAVIO}`],
  ["a player of another team", ZECA],
  ["an unknown player", "#/players/player:nobody"],
] as const) {
  test(`${name} is translated, and fits longer and larger text`, async ({ page }) => {
    await openIn(page, "Pseudo", address);
    const tabs = main(page).getByRole("tab");
    const expectFits = async () => {
      await expectNothingClipped(page);
      await expectAllTranslated(page, WORLD);
      for (const one of await tabs.all()) {
        await one.click();
        await expectNothingClipped(page);
        await expectAllTranslated(page, WORLD);
      }
    };
    await expectFits();
    await page.evaluate(() => {
      document.documentElement.style.fontSize = "200%";
    });
    await expectFits();
  });
}
