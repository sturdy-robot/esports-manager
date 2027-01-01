// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, type Page } from "@playwright/test";

/**
 * No accessibility rule that axe can test is broken. While a list or dialog is
 * open, pass its selector: Radix hides the page behind it and keeps the focus
 * inside, which axe reports as a mistake when it scans the whole page.
 */
export async function expectAccessible(page: Page, open?: string): Promise<void> {
  const scan = new AxeBuilder({ page });
  const { violations } = await (open ? scan.include(open) : scan).analyze();
  expect(violations).toEqual([]);
}

/** No text is cut off, and the page doesn't scroll sideways. */
export async function expectNothingClipped(page: Page): Promise<void> {
  const clipped = await page.evaluate(() =>
    [document.documentElement, ...document.querySelectorAll("body *")]
      // Text only for screen readers is a single pixel on purpose.
      .filter((element) => element.clientWidth !== 1)
      .filter((element) => {
        const hides = getComputedStyle(element).overflowX !== "visible";
        const isPage = element === document.documentElement;
        return (hides || isPage) && element.scrollWidth > element.clientWidth + 1;
      })
      .map((element) => element.outerHTML.slice(0, 120)),
  );
  expect(clipped).toEqual([]);
}

/** Every visible text went through the pseudo-language, except `allowed`. */
export async function expectAllTranslated(page: Page, allowed: readonly string[]): Promise<void> {
  const texts = await page.evaluate(() => {
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    const found: string[] = [];
    while (walker.nextNode()) {
      const parent = walker.currentNode.parentElement;
      const text = walker.currentNode.textContent?.trim() ?? "";
      const isIcon = parent?.closest("[aria-hidden=true]");
      if (text && !isIcon && parent?.checkVisibility()) {
        found.push(text);
      }
    }
    return found;
  });
  const plain = texts
    // A number on its own is the same in every language.
    .filter((text) => /\p{Letter}/u.test(text))
    .filter((text) => !text.includes("~") && !allowed.includes(text));
  expect(texts.length).toBeGreaterThan(0);
  expect(plain).toEqual([]);
}

/** Everything the user can press is at least 44 by 44 pixels (ADR 0010). */
export async function expectTouchSized(page: Page): Promise<void> {
  const small = await page.evaluate(() =>
    [
      ...document.querySelectorAll(
        "a, button, input, textarea, [role=option], [role=tab], [role=menuitem]",
      ),
    ]
      .filter((element) => element.checkVisibility() && !element.closest("[aria-hidden=true]"))
      .filter((element) => {
        // Pressing the label around a checkbox presses the checkbox.
        const target = element.closest("label") ?? element;
        const { width, height } = target.getBoundingClientRect();
        // An element between two pixels measures a hair under its real size.
        return width < 43.99 || height < 43.99;
      })
      .map((element) => element.outerHTML.slice(0, 120)),
  );
  expect(small).toEqual([]);
}

/**
 * Opens a page in another language. What comes before the `#` of the address
 * asks the stand-in for a career, such as `?day=free#/home`.
 */
export async function openIn(page: Page, language: string, address: string): Promise<void> {
  const [career = "", place = ""] = address.split("#");
  await page.goto(`/${career}#/settings`);
  await page.getByRole("combobox").click();
  await page.getByRole("option", { name: language }).click();
  await page.evaluate((next) => {
    window.location.hash = next;
  }, place);
  await expect(page.getByRole("combobox")).toHaveCount(0);
  await expect(page.locator("h1")).toBeVisible();
}
