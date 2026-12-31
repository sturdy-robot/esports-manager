// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { ReactLocalization } from "@fluent/react";
import { expect, test } from "vitest";
import { messagesFor } from "../lib/languages";
import { coachPictureName } from "./coachPictureName";

test("every picture has its own words", () => {
  // Nothing here has markup, and Node has no page to read it with.
  const l10n = new ReactLocalization([messagesFor("en")], () => []);
  const files = Object.keys(import.meta.glob("../assets/coaches/*.webp"));
  const words = files.map((file) => {
    const id = file.replace("../assets/coaches/", "picture:").replace(".webp", "");
    return coachPictureName(l10n, id);
  });
  expect(new Set(words).size).toBe(files.length);
  expect(words.filter((one) => one === "" || one.startsWith("Silhouette"))).toEqual([]);
});
