// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type {
  BracketFact,
  BracketMatchView,
  BracketOutcome,
  BracketSource,
  PartName,
  RoundName,
} from "../bindings";

/** The day of a career, and whether its matches are over. */
export interface Moment {
  readonly today: string;
  readonly isPlayed: boolean;
  /** A game after the last match day, to decide a tie. */
  readonly tie?: "waits" | "played";
}

export const isOver = (day: string, { today, isPlayed }: Moment) =>
  isPlayed ? day <= today : day < today;

/** The last day of the table that the teams come from. */
const TABLE_ENDS = "2027-02-13";

interface Plan {
  readonly round: RoundName;
  readonly part: PartName;
  readonly column: number;
  readonly day: string;
  readonly best_of: number;
  readonly sides: readonly [BracketSource, BracketSource];
  readonly score: readonly [number, number];
  readonly winner: BracketOutcome;
  readonly loser: BracketOutcome;
}

const place = (place: number): BracketSource => ({ kind: "place", stage: "Regular season", place });
const from = (place: number): BracketSource => ({ kind: "place", stage: "Play-in", place });
const winner = (of: number): BracketSource => ({ kind: "winner", of });
const loser = (of: number): BracketSource => ({ kind: "loser", of });
const playsOn = (of: number): BracketOutcome => ({ kind: "plays_on", of });
const OUT: BracketOutcome = { kind: "out" };
const GOES_ON: BracketOutcome = { kind: "goes_on", stage: "Playoffs" };

const PLAY_IN_PLAN: readonly Plan[] = [
  {
    round: { kind: "places", first: 5, second: 6 },
    part: "single",
    column: 1,
    day: "2027-02-17",
    best_of: 3,
    sides: [place(5), place(6)],
    score: [2, 0],
    winner: GOES_ON,
    loser: playsOn(2),
  },
  {
    round: { kind: "places", first: 7, second: 8 },
    part: "single",
    column: 1,
    day: "2027-02-17",
    best_of: 3,
    sides: [place(7), place(8)],
    score: [2, 1],
    winner: playsOn(2),
    loser: OUT,
  },
  {
    round: { kind: "last_place" },
    part: "single",
    column: 2,
    day: "2027-02-18",
    best_of: 5,
    sides: [loser(0), winner(1)],
    score: [3, 2],
    winner: GOES_ON,
    loser: OUT,
  },
];

const PLAYOFFS_PLAN: readonly Plan[] = [
  {
    round: { kind: "number", number: 1 },
    part: "upper",
    column: 1,
    day: "2027-02-19",
    best_of: 3,
    sides: [place(4), from(1)],
    score: [0, 2],
    winner: playsOn(2),
    loser: playsOn(4),
  },
  {
    round: { kind: "number", number: 1 },
    part: "upper",
    column: 1,
    day: "2027-02-19",
    best_of: 3,
    sides: [place(3), from(2)],
    score: [2, 1],
    winner: playsOn(3),
    loser: playsOn(4),
  },
  {
    round: { kind: "semifinal" },
    part: "upper",
    column: 2,
    day: "2027-02-20",
    best_of: 5,
    sides: [place(1), winner(0)],
    score: [2, 3],
    winner: playsOn(5),
    loser: playsOn(6),
  },
  {
    round: { kind: "semifinal" },
    part: "upper",
    column: 2,
    day: "2027-02-20",
    best_of: 5,
    sides: [place(2), winner(1)],
    score: [3, 0],
    winner: playsOn(5),
    loser: playsOn(7),
  },
  {
    round: { kind: "lower", number: 1 },
    part: "lower",
    column: 2,
    day: "2027-02-20",
    best_of: 3,
    sides: [loser(0), loser(1)],
    score: [0, 2],
    winner: playsOn(6),
    loser: OUT,
  },
  {
    round: { kind: "upper_final" },
    part: "upper",
    column: 3,
    day: "2027-02-21",
    best_of: 5,
    sides: [winner(2), winner(3)],
    score: [1, 3],
    winner: playsOn(9),
    loser: playsOn(8),
  },
  {
    round: { kind: "lower", number: 2 },
    part: "lower",
    column: 3,
    day: "2027-02-21",
    best_of: 5,
    sides: [loser(2), winner(4)],
    score: [3, 1],
    winner: playsOn(7),
    loser: OUT,
  },
  {
    round: { kind: "lower", number: 3 },
    part: "lower",
    column: 4,
    day: "2027-02-22",
    best_of: 5,
    sides: [loser(3), winner(6)],
    score: [2, 3],
    winner: playsOn(8),
    loser: OUT,
  },
  {
    round: { kind: "lower_final" },
    part: "lower",
    column: 5,
    day: "2027-02-27",
    best_of: 5,
    sides: [loser(5), winner(7)],
    score: [0, 3],
    winner: playsOn(9),
    loser: OUT,
  },
  {
    round: { kind: "grand_final" },
    part: "final",
    column: 6,
    day: "2027-02-28",
    best_of: 5,
    sides: [winner(5), winner(8)],
    score: [1, 3],
    winner: { kind: "champion" },
    loser: OUT,
  },
];

/** The teams in the order of the table, once it is over. */
export type Seeds = readonly string[];

/** The matches of a stage, as far as they are known on this day. */
function matches(
  plan: readonly Plan[],
  moment: Moment,
  seed: (stage: string, place: number) => string | null,
): BracketMatchView[] {
  const teamOf = (source: BracketSource): string | null => {
    switch (source.kind) {
      case "place":
        return seed(source.stage, source.place);
      case "seed":
        return null;
      case "winner":
      case "loser": {
        const before = plan[source.of];
        if (!before || !isOver(before.day, moment)) {
          return null;
        }
        const isFirst = before.score[0] > before.score[1] === (source.kind === "winner");
        return teamOf(before.sides[isFirst ? 0 : 1]);
      }
    }
  };
  return plan.map(({ sides, score, day, ...rest }, index) => ({
    ...rest,
    day,
    hour: 13 + 3 * plan.slice(0, index).filter((one) => one.day === day).length,
    first: { team: teamOf(sides[0]), from: sides[0] },
    second: { team: teamOf(sides[1]), from: sides[1] },
    score: isOver(day, moment) ? [score[0], score[1]] : null,
  }));
}

const DEFAULT_SEEDS: Seeds = ["a", "b", "c", "d", "e", "f", "g", "h"].map((id) => `team:${id}`);

export function playIn(moment: Moment, seeds: Seeds = DEFAULT_SEEDS): BracketMatchView[] {
  return matches(PLAY_IN_PLAN, moment, (_, place) =>
    isOver(TABLE_ENDS, moment) ? (seeds[place - 1] ?? null) : null,
  );
}

export function playoffs(moment: Moment, seeds: Seeds = DEFAULT_SEEDS): BracketMatchView[] {
  const [first, , last] = playIn(moment, seeds);
  const winnerOf = (match: BracketMatchView | undefined) => {
    const score = match?.score;
    return (score && (score[0] > score[1] ? match.first.team : match.second.team)) ?? null;
  };
  return matches(PLAYOFFS_PLAN, moment, (stage, place) => {
    if (stage === "Play-in") {
      return winnerOf(place === 1 ? first : last);
    }
    return isOver(TABLE_ENDS, moment) ? (seeds[place - 1] ?? null) : null;
  });
}

export const PLAY_IN_FACTS: BracketFact[] = [
  { kind: "gives_places", count: 2, stage: "Playoffs" },
  { kind: "second_chance", first: 5, last: 6 },
  { kind: "must_win", first: 7, last: 8, times: 2 },
];

export const PLAYOFFS_FACTS: BracketFact[] = [
  { kind: "two_losses" },
  { kind: "skips", count: 2, stage: "Regular season" },
];
