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

const button = (page: Page, name: string | RegExp) =>
  page.getByRole("button", { name, exact: true });
const dialog = (page: Page) => page.getByRole("dialog", { name: "Which part of your picture?" });
const square = (page: Page) => button(page, "The part to keep. Arrow keys move it.");
const own = (page: Page) => page.getByRole("radio", { name: "Your own picture" });

/** The words in the file say which photo the stand-in for Rust sees in it. */
async function choose(page: Page, photo: string, name = "me.jpg", from = "Use my own") {
  const chooser = page.waitForEvent("filechooser");
  await button(page, from).click();
  const buffer = Buffer.from(photo);
  await (await chooser).setFiles({ name, mimeType: "image/jpeg", buffer });
}

/** The part that the game was asked to cut. */
async function cut(page: Page): Promise<unknown> {
  await button(page, "Use this part").click();
  await expect(dialog(page)).toBeHidden();
  return JSON.parse((await page.evaluate(() => sessionStorage.getItem("cut"))) ?? "null");
}

async function expectGood(page: Page, open?: string): Promise<void> {
  await expectAccessible(page, open);
  await expectTouchSized(page);
  await expectNothingClipped(page);
}

test.beforeEach(async ({ page }) => {
  await page.goto("/?career=none#/new");
  await button(page, "Next").click();
  await expect(page.getByRole("heading", { name: "Who are you?" })).toBeFocused();
});

// spec: GAME-012
test("the coach gets the part of a photo that the user chose", async ({ page }) => {
  await page.getByRole("textbox", { name: "Name" }).fill("Rafa Moraes");
  await choose(page, "a photo");
  await expect(dialog(page)).toContainText("Rafa Moraes");
  await expect(dialog(page)).not.toContainText("blurry");
  await expectGood(page, "[role=dialog]");

  expect(await cut(page)).toEqual({ left: 500, top: 0, side: 3000 });
  await expect(own(page)).toBeChecked();
  await expect(button(page, "Use another file")).toBeFocused();
  await expectGood(page);

  // It stays there after the user looks at another one.
  await page.getByRole("radio", { name: /^Black bob/ }).click();
  await expect(own(page)).not.toBeChecked();
  await own(page).click();

  await page.getByRole("radio", { name: "She", exact: true }).click();
  await page.getByRole("combobox", { name: "Nationality" }).fill("braz");
  await page.getByRole("option", { name: "Brazil" }).click();
  await button(page, "Next").click();
  await button(page, "Next").click();
  await expect(page.locator("main img[src^=data]").first()).toBeVisible();
  await button(page, "Start").click();
  await expect(page.getByRole("heading", { level: 1, name: /February/ })).toBeFocused();
  const started = await page.evaluate(() => sessionStorage.getItem("started"));
  const choices = JSON.parse(started ?? "{}");
  expect(choices.picture).toEqual({ own: expect.stringMatching(/^data:image/) });
  expect(choices).not.toHaveProperty("ownPicture");
});

test("the square follows the mouse, and its corners change its size", async ({ page }) => {
  await choose(page, "a photo");
  const smaller = button(page, "Smaller");
  for (let time = 0; time < 10; time += 1) {
    await smaller.click();
  }
  const before = await square(page).boundingBox();
  if (!before) {
    throw new Error("the square has no place");
  }
  const [x, y] = [before.x + before.width / 2, before.y + before.height / 2];
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x + 20, y - 10, { steps: 4 });
  await page.mouse.up();
  // The mouse is up, so this changes nothing.
  await page.mouse.move(x, y);
  const moved = await square(page).boundingBox();
  expect(moved?.x).toBeCloseTo(before.x + 20, 0);
  expect(moved?.y).toBeCloseTo(before.y - 10, 0);
  expect(moved?.width).toBeCloseTo(before.width, 1);

  const corner = { x: before.x + 20 + 5, y: before.y - 10 + 5 };
  await page.mouse.move(corner.x, corner.y);
  await page.mouse.down();
  await page.mouse.move(corner.x + 30, corner.y + 30, { steps: 4 });
  await page.mouse.up();
  const pulled = await square(page).boundingBox();
  expect(pulled?.width).toBeLessThan(before.width - 15);
  const right = (pulled?.x ?? 0) + (pulled?.width ?? 0);
  expect(right).toBeCloseTo(before.x + 20 + before.width, 0);
});

test("a press beside the square brings it there", async ({ page }) => {
  await choose(page, "a photo");
  await square(page).click({ position: { x: 100, y: 100 } });
  const photo = dialog(page).locator("img").first();
  await photo.click({ position: { x: 3, y: 100 }, force: true });
  expect(await cut(page)).toEqual({ left: 0, top: 0, side: 3000 });
});

test("everything works with the keyboard", async ({ page }) => {
  await choose(page, "a photo");
  await square(page).focus();
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowDown");
  const slider = page.getByRole("slider", { name: "Size" });
  await expect(slider).toHaveAttribute("aria-valuetext", /3,000/);
  await slider.press("ArrowLeft");
  await expect(slider).toHaveAttribute("aria-valuetext", /2,971/);
  await slider.press("End");
  await expect(slider).toHaveAttribute("aria-valuetext", /3,000/);
  await slider.press("Home");
  await expect(slider).toHaveAttribute("aria-valuetext", /128/);
  await expect(button(page, /^\W?Smaller\W+The square can't be smaller/)).toHaveAttribute(
    "aria-disabled",
    "true",
  );
  await button(page, "Down").press("Enter");
  await button(page, "Right").press("Enter");
  // The middle was at 1926 and 1500.
  expect(await cut(page)).toEqual({ left: 1937, top: 1511, side: 128 });
});

test("nothing changes when the user leaves the dialog", async ({ page }) => {
  await choose(page, "a photo");
  await expect(dialog(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toBeHidden();
  await choose(page, "a tall photo");
  await button(page, "Cancel").click();
  await expect(dialog(page)).toBeHidden();
  await expect(own(page)).toHaveCount(0);
  await expect(page.getByRole("radio", { name: /^Black hair parted/ })).toBeChecked();
});

test("the user can choose another file in the dialog", async ({ page }) => {
  await choose(page, "a photo");
  await choose(page, "a tall photo", "tall.jpg", "Use another file");
  await expect(dialog(page)).toBeVisible();
  await expectGood(page, "[role=dialog]");
  expect(await cut(page)).toEqual({ left: 0, top: 500, side: 1000 });
});

// spec: GAME-013
test("a small picture says that it can be blurry", async ({ page }) => {
  await choose(page, "a small photo");
  await expect(dialog(page)).toContainText(/only \W?200\W? × \W?200\W? pixels/);
  await expectGood(page, "[role=dialog]");
  expect(await cut(page)).toEqual({ left: 0, top: 0, side: 200 });
});

// spec: GAME-014
test("a file that can't be used says why, and the coach keeps their picture", async ({ page }) => {
  await page.getByRole("radio", { name: /^Black bob/ }).click();
  for (const [content, reason] of [
    ["some text", /me\.png\W+ isn't a PNG, JPEG or WebP picture/],
    ["half a photo", /can't open \W+me\.png/],
    ["a tiny photo", /at least \W?128\W? pixels/],
    ["a huge photo", /more than \W?50\W? megapixels/],
    ["x".repeat(1024 * 1024 + 1), /larger than \W?1\W? MB/],
  ] as const) {
    await choose(page, content, "me.png");
    await expect(page.getByText(reason)).toBeVisible();
    await expect(dialog(page)).toBeHidden();
  }
  await expect(page.getByRole("radio", { name: /^Black bob/ })).toBeChecked();
  await expectGood(page);
  await choose(page, "a photo");
  await button(page, "Cancel").click();
  await expect(page.getByText(/larger than/)).toBeHidden();
});

test("large text and longer words fit in the dialog", async ({ page }) => {
  await page.addStyleTag({ content: "html { font-size: 200%; }" });
  await choose(page, "a small photo");
  await expect(dialog(page)).toBeVisible();
  await expectNothingClipped(page);
});

test("every text of the dialog is translated", async ({ page }) => {
  await page.goto("/?career=none#/settings");
  await page.getByRole("combobox", { name: "Language" }).click();
  await page.getByRole("option", { name: "Pseudo" }).click();
  await page.evaluate(() => {
    window.location.hash = "#/new";
  });
  await page.locator("footer button").last().click();
  await page.locator("input[type=file]").setInputFiles({
    name: "me.jpg",
    mimeType: "image/jpeg",
    buffer: Buffer.from("a small photo"),
  });
  await expect(page.getByRole("dialog")).toBeVisible();
  await expectAllTranslated(page, [
    "GPL-3.0-or-later",
    "Chess coach",
    "You taught openings at a school.",
  ]);
  await expectNothingClipped(page);
});
