// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { FluentBundle, FluentResource } from "@fluent/bundle";
import { expect, test } from "vitest";
import english from "../../locales/en/main.ftl?raw";
import portuguese from "../../locales/pt-BR/main.ftl?raw";
import { ordinal } from "./ordinal";

function write(language: string, messages: string, place: number): string {
  const bundle = new FluentBundle(language, { useIsolating: false });
  bundle.addResource(new FluentResource(messages));
  const message = bundle.getMessage("place-ordinal")?.value ?? "";
  return bundle.formatPattern(message, { place: ordinal(place) });
}

test("English places have their own endings", () => {
  const places = [1, 2, 3, 4, 11, 12, 13, 21, 22];
  expect(places.map((place) => write("en", english, place))).toEqual([
    "1st",
    "2nd",
    "3rd",
    "4th",
    "11th",
    "12th",
    "13th",
    "21st",
    "22nd",
  ]);
});

test("Portuguese places all end in the same way", () => {
  expect([1, 2, 10].map((place) => write("pt-BR", portuguese, place))).toEqual(["1º", "2º", "10º"]);
});
