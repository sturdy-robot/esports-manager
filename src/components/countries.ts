// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactLocalization } from "@fluent/react";
import { languageOf } from "../lib/languages";

/** The usual names of these are much shorter than the official ones. */
const SHORT = ["HK", "MO", "PS"];

type Namer = (code: string) => string;

/** Names countries in the language of the texts. The system knows all but four. */
function namer(l10n: ReactLocalization): Namer {
  const language = languageOf(l10n);
  const names = new Intl.DisplayNames(language, { type: "region" });
  const short = new Intl.DisplayNames(language, { type: "region", style: "short" });
  return (code) => {
    switch (code) {
      case "GB-ENG":
        return l10n.getString("country-england");
      case "GB-SCT":
        return l10n.getString("country-scotland");
      case "GB-WLS":
        return l10n.getString("country-wales");
      case "GB-NIR":
        return l10n.getString("country-northern-ireland");
      default:
        return (SHORT.includes(code) ? short : names).of(code) ?? code;
    }
  };
}

/** The name of one country in the language of the texts. */
export function countryName(l10n: ReactLocalization, code: string): string {
  return namer(l10n)(code);
}

interface Country {
  readonly code: string;
  readonly name: string;
  /** Another name that people look for. */
  readonly alias?: string;
}

/** The countries by name. */
export function countriesByName(
  l10n: ReactLocalization,
  codes: readonly string[],
): readonly Country[] {
  const nameOf = namer(l10n);
  const order = new Intl.Collator(languageOf(l10n));
  return codes
    .map((code) => ({
      code,
      name: nameOf(code),
      ...(code.startsWith("GB-") && { alias: nameOf("GB") }),
    }))
    .sort((one, other) => order.compare(one.name, other.name));
}
