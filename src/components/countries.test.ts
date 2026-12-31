// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { ReactLocalization } from "@fluent/react";
import { expect, test } from "vitest";
import { messagesFor } from "../lib/languages";
import { countriesByName } from "./countries";

const named = (language: string, codes: readonly string[]) =>
  // Nothing here has markup, and Node has no page to read it with.
  countriesByName(new ReactLocalization([messagesFor(language)], () => []), codes);

test("countries are in the order of the language", () => {
  const codes = ["ZW", "BR", "ZA", "KR"];
  const names = (language: string) => named(language, codes).map(({ name }) => name);
  expect(names("en")).toEqual(["Brazil", "South Africa", "South Korea", "Zimbabwe"]);
  // Not after Zimbabwe, where the letter's number would put it.
  expect(names("pt-BR")).toEqual(["África do Sul", "Brasil", "Coreia do Sul", "Zimbábue"]);
});

// spec: PLYR-012
test("the nations of the United Kingdom have names, and its own finds them", () => {
  const codes = ["GB-ENG", "GB-NIR", "GB-SCT", "GB-WLS"];
  const alias = "Reino Unido";
  expect(named("pt-BR", codes)).toEqual([
    { code: "GB-SCT", name: "Escócia", alias },
    { code: "GB-ENG", name: "Inglaterra", alias },
    { code: "GB-NIR", name: "Irlanda do Norte", alias },
    { code: "GB-WLS", name: "País de Gales", alias },
  ]);
});

test("a long official name gives way to the usual one", () => {
  expect(named("en", ["HK", "PS"]).map(({ name }) => name)).toEqual(["Hong Kong", "Palestine"]);
});
