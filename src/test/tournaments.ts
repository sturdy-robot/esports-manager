// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type {
  MatchDayView,
  RoundRobinView,
  StageView,
  TableLine,
  TeamSummary,
  TournamentLine,
  TournamentPage,
  TournamentSummary,
} from "../bindings";
import { TEAM } from "./team";

const LOGO = TEAM.logo ?? null;

const TODAY = "2027-02-10";

const TEAMS: readonly TeamSummary[] = [
  TEAM,
  ...["Boitatá", "Café Preto", "Capivara Esports", "Chaleira", "Garoa", "Pipoca", "Trovoada"].map(
    (name) => ({ id: `team:${name.split(" ")[0]?.toLowerCase()}`, name, logo: LOGO }),
  ),
];

/** Who meets on each day, by their place in `TEAMS`. The first of each pair won. */
const DAYS: readonly (readonly [string, readonly (readonly [number, number])[]])[] = [
  [
    "2027-01-16",
    [
      [0, 1],
      [2, 3],
      [4, 5],
      [7, 6],
    ],
  ],
  [
    "2027-01-23",
    [
      [0, 2],
      [4, 1],
      [3, 7],
      [5, 6],
    ],
  ],
  [
    "2027-01-30",
    [
      [3, 0],
      [4, 2],
      [7, 1],
      [5, 6],
    ],
  ],
  [
    "2027-02-06",
    [
      [0, 4],
      [3, 5],
      [2, 6],
      [7, 1],
    ],
  ],
  [
    TODAY,
    [
      [0, 5],
      [4, 7],
      [3, 6],
      [2, 1],
    ],
  ],
  [
    "2027-02-13",
    [
      [0, 6],
      [3, 1],
      [4, 2],
      [5, 7],
    ],
  ],
];

const idOf = (place: number) => TEAMS[place]?.id ?? "";

const days: readonly MatchDayView[] = DAYS.map(([day, pairs], index) => ({
  number: index + 1,
  day,
  matches: pairs.map(([winner, loser], order) => {
    // The winner isn't always the team that comes first.
    const isSwapped = order % 2 === 1;
    return {
      first: idOf(isSwapped ? loser : winner),
      second: idOf(isSwapped ? winner : loser),
      hour: 13 + order,
      score: day < TODAY ? (isSwapped ? [0, 1] : [1, 0]) : null,
    };
  }),
}));

function lines(): readonly TableLine[] {
  const played = DAYS.filter(([day]) => day < TODAY).flatMap(([, pairs]) => pairs);
  return TEAMS.map(({ id }, team) => {
    const last = played.filter((pair) => pair.includes(team)).map(([winner]) => winner === team);
    const won = last.filter(Boolean).length;
    return { team: id, won, lost: last.length - won, last };
  })
    .sort((a, b) => b.won - a.won)
    .map((line, index) => ({ place: index + 1, ...line }));
}

function roundRobin(): RoundRobinView {
  const table = lines();
  return {
    best_of: 1,
    table: [
      { leads_to: { stage: "Playoffs", skip: 2, more: null }, lines: table.slice(0, 4) },
      {
        leads_to: { stage: "Play-in", skip: 0, more: { count: 2, stage: "Playoffs" } },
        lines: table.slice(4, 7),
      },
      { leads_to: null, lines: table.slice(7) },
    ],
    days: [...days],
  };
}

const STAGES: readonly StageView[] = [
  {
    key: "regular",
    name: "Regular season",
    starts: "2027-01-16",
    ends: "2027-02-13",
    every_team: true,
    round_robin: roundRobin(),
  },
  {
    key: "play_in",
    name: "Play-in",
    starts: "2027-02-17",
    ends: "2027-02-18",
    every_team: false,
    round_robin: null,
  },
  {
    key: "playoffs",
    name: "Playoffs",
    starts: "2027-02-20",
    ends: "2027-02-28",
    every_team: false,
    round_robin: null,
  },
];

const SPLITS = [
  { key: "cup", name: "Lagoon Cup", starts: "2027-01-16", ends: "2027-02-28" },
  { key: "split_1", name: "Split 1", starts: "2027-03-27", ends: "2027-06-05" },
] as const;
const [CUP, SPLIT_1] = SPLITS;

const tournament = (id: string, name: string, full_name: string | null): TournamentSummary => ({
  id: `tournament:${id}`,
  name,
  full_name,
  logo: LOGO,
});

const LAGOON = tournament("lagoon", "Lagoon League", null);

const LINES: readonly TournamentLine[] = [
  {
    tournament: LAGOON,
    region: "Brazil",
    teams: 8,
    is_yours: true,
    now: { kind: "match_day", number: 5 },
    split: CUP,
  },
  {
    tournament: tournament("river", "RIO", "League of the River"),
    region: "Korea",
    teams: 10,
    is_yours: false,
    now: { kind: "stage", name: "Playoffs" },
    split: CUP,
  },
  {
    tournament: tournament("tides", "Tides", null),
    region: "China",
    teams: 14,
    is_yours: false,
    now: { kind: "over" },
    split: SPLIT_1,
  },
  {
    tournament: tournament("summit", "First Summit", null),
    region: null,
    teams: 8,
    is_yours: false,
    now: { kind: "starts", day: "2027-03-08" },
    split: { key: "event", name: "First Summit", starts: "2027-03-08", ends: "2027-03-20" },
  },
];

/** A stage of a split whose calendar isn't out yet. */
function withoutCalendar(stage: StageView): StageView {
  const { round_robin } = stage;
  return { ...stage, round_robin: round_robin ? { ...round_robin, table: [], days: [] } : null };
}

/** The list, as a page's address asks for it with `/?tournaments=`. */
export function answerTournaments(wanted: string | null): readonly TournamentLine[] {
  switch (wanted) {
    case "broken":
      throw new Error("the tournaments are broken");
    case "none":
      return [];
    default:
      return LINES;
  }
}

/** Only the first tournament has a page. */
export function answerTournament(
  wanted: string | null,
  args: { readonly id: string; readonly split: string | null },
): TournamentPage | null {
  if (wanted === "broken") {
    throw new Error("the tournament is broken");
  }
  if (args.id !== LAGOON.id) {
    return null;
  }
  const isCup = args.split !== SPLIT_1.key;
  return {
    tournament: LAGOON,
    region: "Brazil",
    teams: Object.fromEntries(TEAMS.map((team) => [team.id, team])),
    yours: TEAM.id,
    today: TODAY,
    splits: [...SPLITS],
    split: isCup ? CUP.key : SPLIT_1.key,
    stages: isCup ? [...STAGES] : STAGES.map(withoutCalendar),
    stage: "regular",
  };
}
