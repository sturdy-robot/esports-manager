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

test.use({ timezoneId: "America/Sao_Paulo" });

test.beforeEach(async ({ page }) => {
  await page.clock.setFixedTime(new Date("2026-12-31T12:00:00-03:00"));
});

/** Fluent puts invisible marks around what it fills in, so `.` stands for one. */
async function open(page: Page, variant = ""): Promise<void> {
  await page.goto(`/?${variant}#/load`);
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
}
const save = (page: Page, name: RegExp) =>
  page.getByRole("radiogroup", { name: "Saves" }).getByRole("radio", { name });
const button = (page: Page, name: string) => page.getByRole("button", { name, exact: true });
const loaded = (page: Page) => page.evaluate(() => sessionStorage.getItem("loaded"));
const deleted = (page: Page) => page.evaluate(() => sessionStorage.getItem("deleted"));

/** Cards in a wide window, and a list that opens in a small one. */
async function pickCareer(page: Page, name: RegExp): Promise<void> {
  const card = page.getByRole("radiogroup", { name: "Careers" }).getByRole("radio", { name });
  if (await card.isVisible()) {
    await card.click();
  } else {
    await page.getByRole("combobox", { name: "Career" }).click();
    await page.getByRole("option", { name }).click();
  }
}

test("the list works for everyone", async ({ page }) => {
  await open(page);
  await expect(page.getByRole("heading", { name: "Load game", level: 1 })).toBeVisible();
  await expect(save(page, /Automatic.*10 February 2027.*Yesterday, .22:41/)).toBeChecked();
  await expect(save(page, /Before FURADA.*29 January 2027.*28 December$/)).toBeVisible();
  await expect(save(page, /First day.*4 January 2027.*26 December 2025/)).toBeVisible();
  await expectAccessible(page);
  await expectNothingClipped(page);
  await expectTouchSized(page);
});

test("translates everything and fits longer text", async ({ page }) => {
  await page.goto("/?saves=unreadable#/settings");
  await page.getByRole("combobox", { name: "Language" }).click();
  await page.getByRole("option", { name: "Pseudo" }).click();
  await page.evaluate(() => window.location.assign("#/load"));
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
  // The user wrote these, or a package did.
  const names = ["Before FURADA", "Jacaré Esports", "Rafa Moraes", "LOWD", "Lia Prado"];
  // The browser writes these.
  const dates = [
    "Wednesday, 10 February 2027",
    "Tuesday, 9 February 2027",
    "Friday, 29 January 2027",
    "Monday, 4 January 2027",
    "28 December",
    "26 December 2025",
  ];
  await expectAllTranslated(page, [...names, ...dates]);
  await expectNothingClipped(page);
});

for (const colorScheme of ["dark", "light"] as const) {
  test(`the page and its questions are accessible in the ${colorScheme} theme`, async ({
    page,
  }) => {
    await page.emulateMedia({ colorScheme });
    await open(page);
    await save(page, /9 February/).click();
    await button(page, "Load").click();
    await expect(save(page, /can't read this save/)).toBeVisible();
    await expectAccessible(page);
    for (const [name, role] of [
      ["Rename", "dialog"],
      ["Delete", "alertdialog"],
    ] as const) {
      await button(page, name).click();
      await expect(page.getByRole(role)).toBeVisible();
      await expectAccessible(page, `[role=${role}]`);
      await page.keyboard.press("Escape");
      await expect(page.getByRole(role)).toBeHidden();
    }
  });
}

test("the newest save loads from the main menu", async ({ page }) => {
  await page.goto("/");
  await button(page, "Load game").click();
  await button(page, "Load").click();
  await expect(page).toHaveURL(/#\/squad$/);
  expect(await loaded(page)).toBe("newest");
});

// spec: GAME-005
test("a career says which world it is from", async ({ page }) => {
  await open(page);
  await pickCareer(page, /LOWD/);
  const text = page.getByText(/Golden Age. .1\.2\.0., not installed/).filter({ visible: true });
  await expect(text).toBeVisible();
  await button(page, "Load").click();
  await expect(page).toHaveURL(/#\/squad$/);
  expect(await loaded(page)).toBe("lia");
});

// spec: GAME-021
test("a damaged save says why and can't be loaded", async ({ page }) => {
  await open(page);
  await save(page, /9 February/).click();
  await button(page, "Load").click();
  await expect(page.getByText("`0` can't be the skill of player:pavio")).toBeVisible();
  await expect(button(page, "Load")).toHaveAccessibleDescription("The game can't read this save");
  await button(page, "Load").click({ force: true });
  await expect(page).toHaveURL(/#\/load$/);
  await expect(save(page, /9 February.*can't read this save/)).toBeChecked();
  await expectAccessible(page);
  await expectNothingClipped(page);
  // The others still load.
  await save(page, /10 February/).click();
  await button(page, "Load").click();
  await expect(page).toHaveURL(/#\/squad$/);
});

test("the details can be copied", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await open(page, "saves=unreadable");
  await pickCareer(page, /Can't be read/);
  await button(page, "Copy the details").click();
  await expect(page.getByText("Copied.")).toBeVisible();
  const copied = await page.evaluate(() => navigator.clipboard.readText());
  expect(copied).toBe("`00ff-5.sqlite` is from another version");
});

test("a save that says nothing can't be loaded or renamed", async ({ page }) => {
  await open(page, "saves=unreadable");
  await pickCareer(page, /Can't be read/);
  await expect(button(page, "Load")).toBeDisabled();
  await expect(button(page, "Rename")).toBeHidden();
  await expect(button(page, "Delete career")).toBeHidden();
  await expectAccessible(page);
  await button(page, "Delete").click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Delete" }).click();
  await expect(page.getByRole("alertdialog")).toBeHidden();
  expect(await deleted(page)).toBe("00ff-5.sqlite");
  await expect(save(page, /10 February/)).toBeChecked();
});

// spec: GAME-019
test("a renamed save isn't automatic any more", async ({ page }) => {
  await open(page);
  await button(page, "Rename").click();
  const dialog = page.getByRole("dialog");
  const name = dialog.getByRole("textbox", { name: "Name" });
  await expect(name).toBeFocused();
  await expect(name).toHaveValue("Automatic");
  await expectAccessible(page, "[role=dialog]");
  await expectTouchSized(page);

  await name.fill(" ");
  await dialog.getByRole("button", { name: "Rename" }).click();
  await expect(name).toHaveAccessibleDescription(/^Write a name with 1 to .40. characters\.$/);
  await name.fill("full");
  await name.press("Enter");
  await expect(name).toHaveAccessibleDescription(/The disk is full/);
  await name.fill("Before the derby");
  await name.press("Enter");
  await expect(dialog).toBeHidden();
  await expect(save(page, /Before the derby.*10 February/)).toBeChecked();
  await expect(button(page, "Rename")).toBeFocused();
});

test("deleting a save asks first, and the safe answer has the focus", async ({ page }) => {
  await open(page);
  await save(page, /Before FURADA/).click();
  await button(page, "Delete").click();
  const question = page.getByRole("alertdialog", { name: /^Delete “.Before FURADA.”\?$/ });
  await expect(question).toHaveAccessibleDescription(
    /from .Friday, 29 January 2027.\. .Your other .3. saves of this career stay\.. You can't undo this\.$/,
  );
  await expect(question.getByRole("button", { name: "Keep it" })).toBeFocused();
  await expectAccessible(page, "[role=alertdialog]");
  await expectTouchSized(page);
  await page.mouse.click(2, 2);
  await expect(question).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(question).toBeHidden();
  await expect(save(page, /Before FURADA/)).toBeVisible();

  await button(page, "Delete").click();
  await question.getByRole("button", { name: "Delete" }).click();
  await expect(question).toBeHidden();
  await expect(save(page, /Before FURADA/)).toBeHidden();
  expect(await deleted(page)).toBe("before");
  await expect(button(page, "Delete")).toBeFocused();
});

// spec: GAME-020
test("deleting a career says how many saves go", async ({ page }) => {
  await open(page);
  await button(page, "Delete career").click();
  const question = page.getByRole("alertdialog", {
    name: /^Delete .Rafa Moraes.'s career at .Jacaré Esports.\?$/,
  });
  await expect(question).toHaveAccessibleDescription(
    /^.All .4. saves go, from .4 January 2027. to .10 February 2027.\./,
  );
  await question.getByRole("button", { name: /^Delete .4. saves$/ }).click();
  await expect(question).toBeHidden();
  expect(await deleted(page)).toBe("newest damaged before first");

  await button(page, "Delete").click();
  const last = page.getByRole("alertdialog");
  await expect(last).toHaveAccessibleDescription(/only save of this career, so the career goes/);
  await last.getByRole("button", { name: "Delete" }).click();
  // Nothing that had the focus is left.
  await expect(page.getByText("No saves yet")).toBeVisible();
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
});

test("the focus goes to the title when the button that had it goes away", async ({ page }) => {
  await open(page, "saves=unreadable");
  for (const count of [/^Delete .4. saves$/, "Delete the save"]) {
    await button(page, "Delete career").click();
    const question = page.getByRole("alertdialog");
    await question.getByRole("button", { name: count }).click();
    await expect(question).toBeHidden();
  }
  // What can't be read has no career to delete.
  await expect(button(page, "Delete career")).toBeHidden();
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
});

test("a save that can't be deleted says so, and can be tried again", async ({ page }) => {
  await open(page, "saves=stuck");
  await button(page, "Delete").click();
  const question = page.getByRole("alertdialog");
  await question.getByRole("button", { name: "Delete" }).click();
  await expect(question.getByRole("alert")).toContainText("couldn't delete everything");
  await question.getByRole("button", { name: "Delete" }).click();
  await expect(question).toBeHidden();
});

// spec: GAME-024
test("a save goes to a file that is named after the career", async ({ page }) => {
  await open(page);
  await save(page, /Before FURADA/).click();
  await button(page, "Export").click();
  // It is at the top, and the button can be far below it.
  await expect(page.getByText(/^Exported “.Rafa\.sqlite.”\.$/)).toBeInViewport();
  const exported = await page.evaluate(() => sessionStorage.getItem("exported"));
  expect(exported).toMatch(/^before: .Rafa Moraes., .Jacaré Esports., .29 January 2027.$/);
  await expect(button(page, "Export")).toBeFocused();
  await expectAccessible(page);
  await expectNothingClipped(page);
  await expectTouchSized(page);
});

test("a file that can't be read keeps its name when it is exported", async ({ page }) => {
  await open(page, "saves=unreadable");
  await pickCareer(page, /Can't be read/);
  await expect(page.getByText(/You can still export it for a bug report/)).toBeVisible();
  await button(page, "Export").click();
  await expect(page.getByText(/^Exported/)).toBeVisible();
  const exported = await page.evaluate(() => sessionStorage.getItem("exported"));
  expect(exported).toBe("00ff-5.sqlite: 00ff-5");
});

test("an imported save is selected", async ({ page }) => {
  await open(page);
  await button(page, "Import").click();
  await expect(
    page.getByText(/^Imported “.After the final.” into .Lia Prado.'s career\.$/),
  ).toBeVisible();
  await expect(save(page, /After the final.*12 June 2027.*Today, .10:12/)).toBeChecked();
  await expect(button(page, "Import")).toBeFocused();
  await expectAccessible(page);
  await expectNothingClipped(page);

  // The note goes when it isn't true any more.
  await button(page, "Delete").click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Delete" }).click();
  await expect(page.getByText(/^Imported/)).toBeHidden();
});

// spec: GAME-023
test("a save that is already there is selected", async ({ page }) => {
  await open(page, "files=already");
  await button(page, "Import").click();
  await expect(
    page.getByText(/^You already have “.Before FURADA.” from .Rafa Moraes.'s/),
  ).toBeVisible();
  await expect(save(page, /Before FURADA/)).toBeChecked();
});

for (const [files, name, text] of [
  ["own_folder", "Export", /That folder is the game's own/],
  ["full", "Export", /disk is full, so the game exported nothing/],
  ["refused", "Export", /can't write there/],
  ["not_a_save", "Import", /“.final\.sqlite.” isn't a save of this game/],
  ["newer", "Import", /newer version of the game\. Update the game/],
  ["other_version", "Import", /from another version of the game/],
  ["damaged", "Import", /can't read “.final\.sqlite.”\. .`0` can't be the skill/],
  ["full", "Import", /disk is full, so the game imported nothing/],
  ["refused", "Import", /couldn't copy “.final\.sqlite.”/],
] as const) {
  test(`${name} says why it failed: ${files}`, async ({ page }) => {
    await open(page, `files=${files}`);
    await button(page, name).click();
    await expect(page.getByText(text)).toBeVisible();
    // Nothing else changed.
    await expect(save(page, /10 February/)).toBeChecked();
    await expectAccessible(page);
    await expectNothingClipped(page);
  });
}

test("a closed window changes nothing", async ({ page }) => {
  await open(page, "files=cancel");
  for (const name of ["Export", "Import"]) {
    await button(page, name).click();
    await expect(button(page, name)).toBeEnabled();
  }
  await expect(page.getByText(/^(Exported|Imported|You already)/)).toBeHidden();
  await expect(save(page, /10 February/)).toBeChecked();
});

test("a phone has no window for files", async ({ page }) => {
  await open(page, "files=none");
  await expect(button(page, "Delete")).toBeVisible();
  await expect(button(page, "Import")).toBeHidden();
  await expect(button(page, "Export")).toBeHidden();
});

test("the first save can come from another device", async ({ page }) => {
  await open(page, "saves=none");
  await expect(page.getByText(/bring a save from another device/)).toBeVisible();
  await button(page, "Import a save").click();
  await expect(save(page, /After the final/)).toBeChecked();
  await expect(page.getByText(/^Imported/)).toBeVisible();
  // The button that had the focus is gone.
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
});

test("without saves the page leads to a new game", async ({ page }) => {
  await open(page, "saves=none");
  await expect(page.getByText("No saves yet")).toBeVisible();
  await expectAccessible(page);
  await button(page, "New game").click();
  await expect(page).toHaveURL(/#\/new$/);
});

test("a folder that can't be read says so", async ({ page }) => {
  await open(page, "saves=broken");
  await expect(page.getByRole("alert")).toContainText("couldn't look at your saves");
  await button(page, "Main menu").click();
  await expect(button(page, "Load game")).toBeVisible();
});
