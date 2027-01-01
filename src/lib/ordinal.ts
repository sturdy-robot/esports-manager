// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { FluentNumber } from "@fluent/bundle";

/** A place in a table, for a message that writes it as "1st" or "2nd". */
export function ordinal(place: number): FluentNumber {
  // Fluent picks the variant of a message with the same options.
  const options: Intl.NumberFormatOptions & Intl.PluralRulesOptions = { type: "ordinal" };
  return new FluentNumber(place, options);
}
