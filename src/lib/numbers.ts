// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/**
 * Reads what someone typed, with or without their language's separators. It
 * returns nothing when in doubt: "12.000" is twelve thousand in Portuguese, but
 * in English it may be twelve.
 */
export function readWholeNumber(text: string, language: string): number | undefined {
  const separator = new Intl.NumberFormat(language, { useGrouping: "always" })
    .formatToParts(1_000_000)
    .find((part) => part.type === "group")?.value;
  // People type a normal space where a language writes a narrow one.
  const plain = text.trim().replaceAll(/\s/g, " ");
  const groups = plain.split(separator?.trim() || " ");
  // Hindi has groups of two before the last one.
  const isGrouped = groups.every((group, index) => {
    const isFirst = index === 0;
    const isLast = index === groups.length - 1;
    return isFirst ? /^\d{1,3}$/.test(group) : (isLast ? /^\d{3}$/ : /^\d{2,3}$/).test(group);
  });
  if (!isGrouped && !/^\d+$/.test(plain)) {
    return undefined;
  }
  const number = Number(groups.join(""));
  return Number.isSafeInteger(number) ? number : undefined;
}
