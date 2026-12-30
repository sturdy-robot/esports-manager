// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { expect, test } from "vitest";
import { availableLanguages, messagesFor, pickLanguage } from "./languages";

function title(tag: string): string {
  const bundle = messagesFor(tag);
  const pattern = bundle.getMessage("app-loading")?.value;
  return pattern ? bundle.formatPattern(pattern) : "";
}

test("a release has no pseudo-language", () => {
  expect(availableLanguages(true).map((language) => language.tag)).toEqual(["en", "pt-BR"]);
  expect(availableLanguages(false).map((language) => language.tag)).toContain("en-XA");
});

test("follows the system's language when the game has it", () => {
  expect(pickLanguage(["pt-PT", "fr"])).toBe("pt-BR");
  expect(pickLanguage(["fr-FR"])).toBe("en");
});

test("each language shows its own text", () => {
  expect(title("en")).toBe("Loading");
  expect(title("pt-BR")).toBe("Carregando");
  expect(title("en-XA")).toBe("Lóádíñg~~~");
});
