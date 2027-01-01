// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "vitest";
import { listOf, sentence } from "./list";

test("a list follows the language", () => {
  expect(listOf(["calm", "proud", "loyal"], "en")).toBe("calm, proud, loyal");
  expect(listOf(["calma", "orgulho"], "pt-BR")).toBe("calma e orgulho");
  expect(listOf(["calm"], "en")).toBe("calm");
});

test("a sentence starts with a capital letter", () => {
  expect(sentence("ótimo time", "pt-BR")).toBe("Ótimo time");
  expect(sentence("", "en")).toBe("");
});
