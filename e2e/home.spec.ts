// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "@playwright/test";
import { expectAccessible, expectNothingClipped, expectTouchSized } from "./checks";

test.beforeEach(async ({ page }) => {
  await page.goto("/");
  await expect(page.getByText(/1\.2\.3/)).toBeVisible();
});

test("shows the title and version, and is accessible", async ({ page }) => {
  await expect(page.getByRole("heading", { name: "eSports Manager" })).toBeVisible();
  await expect(page.getByText("Version")).toBeVisible();
  await expectAccessible(page);
  await expectTouchSized(page);
  await expectNothingClipped(page);
});

test("resumes the career in progress", async ({ page }) => {
  await page.getByRole("button", { name: "Resume" }).press("Enter");
  await expect(page.getByRole("heading", { level: 1, name: "Squad" })).toBeFocused();
});

test("outside a career there is nothing to resume", async ({ page }) => {
  await page.goto("/?career=none#/squad");
  await expect(page.getByRole("heading", { name: "eSports Manager" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Settings" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Resume" })).toBeHidden();
});

test("fits text at 200%", async ({ page }) => {
  await page.addStyleTag({ content: "html { font-size: 200%; }" });
  await expectNothingClipped(page);
});
