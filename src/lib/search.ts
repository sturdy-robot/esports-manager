// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

const letters = new Intl.Segmenter(undefined, { granularity: "grapheme" });

/** The text before the match, the match, and the text after it. */
export type Match = readonly [before: string, match: string, after: string];

/**
 * Finds what someone typed inside a text. Capitals and accents don't matter,
 * because not every keyboard can write "Pindaíba".
 */
export function findMatch(text: string, typed: string): Match | undefined {
  const wanted = simplify(typed.trim());
  if (wanted === "") {
    return [text, "", ""];
  }
  // An accent can be a character of its own, so this counts whole letters.
  const written = [...letters.segment(text)].map((letter) => letter.segment);
  const simple = written.map(simplify);
  const start = simple.findIndex((_, index) => simple.slice(index).join("").startsWith(wanted));
  if (start === -1) {
    return undefined;
  }
  let end = start;
  for (let found = ""; found.length < wanted.length; end += 1) {
    found += simple[end];
  }
  return [
    written.slice(0, start).join(""),
    written.slice(start, end).join(""),
    written.slice(end).join(""),
  ];
}

function simplify(text: string): string {
  return text.normalize("NFD").replaceAll(/\p{M}/gu, "").toLowerCase();
}
