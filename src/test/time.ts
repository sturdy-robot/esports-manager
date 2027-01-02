// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type {
  AfterMatch,
  BracketMatchView,
  Career,
  MatchRound,
  MatchSide,
  MatchToday,
  NotMoved,
  OwnMatch,
  TournamentPage,
} from "../bindings";
import type { Moment } from "./bracket";
import { TEAM } from "./team";
import { LAGOON, tournamentPage } from "./tournaments";

/** The days that a page asks for in its address, such as `/?day=free`. */
const MOMENTS: Readonly<Record<string, Moment>> = {
  first: { today: "2027-01-11", isPlayed: false },
  free: { today: "2027-02-08", isPlayed: false },
  played: { today: "2027-02-10", isPlayed: true },
  over: { today: "2027-03-01", isPlayed: false },
  tie: { today: "2027-02-13", isPlayed: false },
  semifinal: { today: "2027-02-20", isPlayed: false },
  playoffs: { today: "2027-02-21", isPlayed: false },
  final: { today: "2027-02-28", isPlayed: false },
  title: { today: "2027-02-28", isPlayed: true },
};
const MATCH_DAY: Moment = { today: "2027-02-10", isPlayed: false };

const RIVALS: MatchToday["rivals"] = [
  {
    id: "player:bento",
    nickname: "Bento",
    role: { id: "role:top", name: "Top" },
    ovr: { least: 74, most: 78 },
  },
  {
    id: "player:zeca",
    nickname: "Zeca",
    role: { id: "role:roamer", name: "Roamer" },
    ovr: { least: 81, most: 85 },
  },
];

/** Time in the stand-in career. A day without a match only passes. */
export class TimeStandIn {
  private moment: Moment;
  private problem: NotMoved | undefined;

  /** With a problem, the first move fails. */
  constructor(day: string | null, problem: string | null) {
    this.moment = MOMENTS[day ?? ""] ?? MATCH_DAY;
    this.problem =
      problem === "damaged"
        ? { damaged: { detail: "no such table: matches" } }
        : problem === "full" || problem === "refused"
          ? problem
          : undefined;
  }

  career(): Career {
    const page = this.page();
    const place = lineOf(page, TEAM.id)?.place;
    return {
      team: TEAM,
      today: this.moment.today,
      has_match_today: this.hasMatch(),
      league: {
        tournament: LAGOON,
        place: hasBegun(page) ? (place ?? null) : null,
        bracket: bracketWith(page) ?? null,
      },
    };
  }

  page(): TournamentPage {
    return tournamentPage(this.moment);
  }

  next(): OwnMatch | null {
    const page = this.page();
    const next = ownGames(page).find(({ score }) => !score);
    return next ? ownMatch(page, next) : null;
  }

  today(): MatchToday[] {
    const page = this.page();
    const morning = side(tournamentPage({ ...this.moment, isPlayed: false }), TEAM.id);
    return ownGames(page)
      .filter(({ day }) => day === this.moment.today)
      .map((game, index) => ({
        game: ownMatch(page, game),
        place_before: index === 0 ? (morning.place ?? null) : null,
        after: game.after,
        rivals: RIVALS,
      }));
  }

  goOn(): null {
    this.failOnce();
    const { today } = this.moment;
    if (!this.hasMatch()) {
      const evening = tournamentPage({ today, isPlayed: true });
      const next = ownGames(evening).find(({ day }) => day > today);
      this.moment = { today: next?.day ?? nextMonday(today), isPlayed: false };
    }
    return null;
  }

  play(): null {
    this.failOnce();
    const { today, isPlayed } = this.moment;
    const hasTie = today === MOMENTS.tie?.today;
    this.moment = {
      today,
      isPlayed: true,
      ...(hasTie && { tie: isPlayed ? ("played" as const) : ("waits" as const) }),
    };
    return null;
  }

  private hasMatch(): boolean {
    const { today } = this.moment;
    return ownGames(this.page()).some(({ day, score }) => day === today && !score);
  }

  private failOnce(): void {
    const { problem } = this;
    this.problem = undefined;
    if (problem) {
      throw problem;
    }
  }
}

function nextMonday(today: string): string {
  const day = new Date(today);
  day.setUTCDate(day.getUTCDate() + (8 - day.getUTCDay() || 7));
  return day.toISOString().slice(0, 10);
}

const roundOf = (page: TournamentPage) => page.stages[0]?.round_robin;
const linesOf = (page: TournamentPage) => roundOf(page)?.table.flatMap(({ lines }) => lines) ?? [];
const lineOf = (page: TournamentPage, team: string) =>
  linesOf(page).find((line) => line.team === team);
const hasBegun = (page: TournamentPage) => linesOf(page).some(({ last }) => last.length > 0);

function side(page: TournamentPage, id: string): MatchSide {
  const line = lineOf(page, id);
  const team = page.teams[id];
  if (!line || !team) {
    throw new Error(`${id} isn't in the table`);
  }
  const { won, lost, last } = line;
  return { team, place: hasBegun(page) ? line.place : null, won, lost, last };
}

interface OwnGame {
  readonly round: MatchRound;
  readonly day: string;
  readonly hour: number;
  readonly best_of: number;
  readonly first: string;
  readonly second: string;
  readonly score: [number, number] | null;
  readonly after: AfterMatch | null;
}

/** Every match of the user's team whose teams are known. */
function ownGames(page: TournamentPage): OwnGame[] {
  const inTable = (roundOf(page)?.days ?? []).flatMap(({ number, day, matches }) =>
    matches.map(({ first, second, hour, score, is_deciding }) => ({
      round: is_deciding
        ? ({ kind: "deciding" } as const)
        : ({ kind: "match_day", number } as const),
      day,
      hour,
      best_of: 1,
      first,
      second,
      score: score ?? null,
      after: null,
    })),
  );
  const inBrackets = page.stages.flatMap(({ name: stage, bracket }) =>
    (bracket?.matches ?? []).flatMap((match) => {
      const { round, day, hour, best_of, score } = match;
      const [first, second] = [match.first.team, match.second.team];
      const after = afterMatch(bracket?.matches ?? [], match);
      return first && second
        ? [
            {
              round: { kind: "bracket", stage, round } as const,
              day,
              hour,
              best_of,
              first,
              second,
              score: score ?? null,
              after,
            },
          ]
        : [];
    }),
  );
  return [...inTable, ...inBrackets].filter(({ first, second }) =>
    [first, second].includes(TEAM.id),
  );
}

function afterMatch(
  matches: readonly BracketMatchView[],
  { first, score, winner, loser }: BracketMatchView,
): AfterMatch | null {
  if (!score) {
    return null;
  }
  const outcome = score[0] > score[1] === (first.team === TEAM.id) ? winner : loser;
  if (outcome.kind !== "plays_on") {
    return outcome;
  }
  const next = matches[outcome.of];
  return next ? { kind: "plays_on", round: next.round, day: next.day } : null;
}

/** The bracket in which the user's team still plays. */
const bracketWith = (page: TournamentPage) =>
  page.stages.find(({ bracket }) =>
    bracket?.matches.some(
      ({ first, second, score }) => !score && [first.team, second.team].includes(TEAM.id),
    ),
  )?.name;

function ownMatch(page: TournamentPage, { after: _, ...own }: OwnGame): OwnMatch {
  const { first, second, score, ...rest } = own;
  const isFirst = first === TEAM.id;
  return {
    ...rest,
    tournament: page.tournament,
    us: side(page, TEAM.id),
    them: side(page, isFirst ? second : first),
    score: score && !isFirst ? [score[1], score[0]] : score,
  };
}
