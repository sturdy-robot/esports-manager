// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

const ACCENTED: Record<string, string> = {
  a: "á",
  c: "ç",
  e: "é",
  i: "í",
  n: "ñ",
  o: "ó",
  u: "ú",
  A: "Á",
  E: "É",
  I: "Í",
  O: "Ó",
  U: "Ú",
};

/**
 * Accents and stretches a text by about a third. Text that stays plain was
 * hard-coded, and text that gets cut off sits in a layout that is too tight.
 */
export function pseudolocalize(text: string): string {
  const accented = [...text].map((letter) => ACCENTED[letter] ?? letter).join("");
  return accented + "~".repeat(Math.ceil(text.trim().length / 3));
}
