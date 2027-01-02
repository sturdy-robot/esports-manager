// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { BracketMatchView, MatchView, PartName } from "../bindings";

/** Everything here is in rem, so it grows with the user's text. */
const COLUMN = 10.75;
const GAP = 1.25;
const ROW = 8;
/** The name of a match, over its teams. */
const NAME = 1.75;
/** The title of a part, over its first matches. */
const TITLE = 1.75;
/** From the top of a match's teams to the line between them. */
const MIDDLE = 2.2;

interface Spot {
  readonly match: BracketMatchView;
  /** Where the teams of the match begin. Its name is over them. */
  readonly start: number;
  readonly top: number;
}

export interface Drawing {
  readonly width: number;
  readonly height: number;
  readonly spots: readonly Spot[];
  /** Where each part with a title begins. */
  readonly parts: readonly { readonly part: PartName; readonly top: number }[];
  /** From each match to the one that its winner plays next, as an SVG path. */
  readonly lines: readonly string[];
}

/** The matches whose winners play in this one. */
const feeders = (match: BracketMatchView | undefined): number[] =>
  match
    ? [match.first, match.second].flatMap(({ from }) => (from.kind === "winner" ? [from.of] : []))
    : [];

const mean = (numbers: readonly number[]) =>
  numbers.reduce((sum, number) => sum + number, 0) / numbers.length;

/**
 * Draws a bracket from the start to the end. Each match is halfway between those
 * that its teams come from.
 */
export function draw(matches: readonly BracketMatchView[]): Drawing {
  const tops = new Map<number, number>();
  const parts: { part: PartName; top: number }[] = [];
  const hasTitles = matches.some(({ part }) => part === "lower");
  let bottom = 0;

  for (const part of ["upper", "lower"] as const) {
    const indexes = matches.flatMap((match, index) => (match.part === part ? [index] : []));
    if (indexes.length === 0) {
      continue;
    }
    if (hasTitles) {
      parts.push({ part, top: bottom });
    }
    let free = bottom + NAME + (hasTitles ? TITLE : 0);
    const place = (index: number): number => {
      const before = feeders(matches[index]).filter((of) => matches[of]?.part === part);
      const top = before.length > 0 ? mean(before.map((of) => tops.get(of) ?? place(of))) : free;
      if (before.length === 0) {
        free += ROW;
      }
      tops.set(index, top);
      return top;
    };
    const isBefore = new Set(indexes.flatMap((index) => feeders(matches[index])));
    // Those that come before others are placed with them.
    for (const index of indexes.filter((one) => !isBefore.has(one))) {
      place(index);
    }
    bottom = free;
  }

  const spots = matches.map((match, index) => ({
    match,
    start: (match.column - 1) * (COLUMN + GAP),
    top: tops.get(index) ?? mean(feeders(match).map((of) => tops.get(of) ?? 0)),
  }));
  const lines = spots.flatMap(({ match, start, top }) =>
    feeders(match).flatMap((of) => {
      const from = spots[of];
      return from
        ? [
            `M${from.start + COLUMN} ${from.top + MIDDLE}H${start - GAP / 2}V${top + MIDDLE}H${start}`,
          ]
        : [];
    }),
  );
  return { width: widthOf(matches), height: bottom, spots, parts, lines };
}

/** How many rem a bracket needs to be drawn. */
export function widthOf(matches: readonly BracketMatchView[]): number {
  const columns = Math.max(...matches.map(({ column }) => column));
  return columns * (COLUMN + GAP) - GAP;
}

/** The matches of a bracket on one day whose teams are known, as a match day has them. */
export function matchesOn(matches: readonly BracketMatchView[], wanted: string): MatchView[] {
  return matches.flatMap(({ day, first, second, hour, score }) =>
    day === wanted && first.team && second.team
      ? [{ first: first.team, second: second.team, hour, score: score ?? null, is_deciding: false }]
      : [],
  );
}

/** The last day of a bracket with a result. */
export function lastDay(matches: readonly BracketMatchView[]): string | undefined {
  return matches
    .filter(({ score }) => score)
    .map(({ day }) => day)
    .toSorted()
    .at(-1);
}
