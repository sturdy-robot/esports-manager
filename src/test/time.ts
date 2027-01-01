// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type {
  Career,
  MatchSide,
  MatchToday,
  NotMoved,
  OwnMatch,
  TournamentPage,
} from "../bindings";
import { TEAM } from "./team";
import { LAGOON, MATCH_DAYS, type Moment, tournamentPage } from "./tournaments";

/** The days that a page asks for in its address, such as `/?day=free`. */
const MOMENTS: Readonly<Record<string, Moment>> = {
  first: { today: "2027-01-11", isPlayed: false },
  free: { today: "2027-02-08", isPlayed: false },
  played: { today: "2027-02-10", isPlayed: true },
  over: { today: "2027-02-15", isPlayed: false },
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
      league: { tournament: LAGOON, place: hasBegun(page) ? (place ?? null) : null },
    };
  }

  page(): TournamentPage {
    return tournamentPage(this.moment);
  }

  next(): OwnMatch | null {
    return ownMatch(this.page(), (_, isOver) => !isOver);
  }

  today(): MatchToday | null {
    const isToday = (day: string) => day === this.moment.today;
    const game = ownMatch(this.page(), isToday);
    const morning = ownMatch(tournamentPage({ ...this.moment, isPlayed: false }), isToday);
    return game && { game, place_before: morning?.us.place ?? null, rivals: RIVALS };
  }

  goOn(): null {
    this.failOnce();
    const { today } = this.moment;
    if (!this.hasMatch()) {
      const next = MATCH_DAYS.find((day) => day > today) ?? nextMonday(today);
      this.moment = { today: next, isPlayed: false };
    }
    return null;
  }

  play(): null {
    this.failOnce();
    this.moment = { ...this.moment, isPlayed: true };
    return null;
  }

  private hasMatch(): boolean {
    return MATCH_DAYS.includes(this.moment.today) && !this.moment.isPlayed;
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

/** The first match of the user's team that is wanted. */
function ownMatch(
  page: TournamentPage,
  isWanted: (day: string, isOver: boolean) => boolean,
): OwnMatch | null {
  const own = (roundOf(page)?.days ?? [])
    .flatMap(({ number, day, matches }) => matches.map((match) => ({ number, day, ...match })))
    .filter(({ first, second }) => [first, second].includes(TEAM.id))
    .find(({ day, score }) => isWanted(day, Boolean(score)));
  if (!own) {
    return null;
  }
  const isFirst = own.first === TEAM.id;
  const score = own.score ?? null;
  return {
    tournament: page.tournament,
    match_day: own.number,
    day: own.day,
    hour: own.hour,
    best_of: 1,
    us: side(page, TEAM.id),
    them: side(page, isFirst ? own.second : own.first),
    score: score && !isFirst ? [score[1], score[0]] : score,
  };
}
