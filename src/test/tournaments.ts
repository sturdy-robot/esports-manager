// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type {
  MatchDayView,
  MatchView,
  RoundRobinView,
  StageView,
  TableLine,
  TeamSummary,
  TournamentLine,
  TournamentPage,
  TournamentSummary,
} from "../bindings";
import { isOver, type Moment, PLAY_IN_FACTS, PLAYOFFS_FACTS, playIn, playoffs } from "./bracket";
import { TEAM } from "./team";

const LOGO = TEAM.logo ?? null;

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
    "2027-02-10",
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

/** The first two of the table meet again, after the last matches. */
const decidingGame = (day: string, { today, tie }: Moment): MatchView[] =>
  tie && day === today
    ? [
        {
          first: idOf(0),
          second: idOf(3),
          hour: 19,
          score: tie === "played" ? [1, 0] : null,
          is_deciding: true,
        },
      ]
    : [];

function days(moment: Moment): MatchDayView[] {
  return DAYS.map(([day, pairs], index) => ({
    number: index + 1,
    day,
    matches: [
      ...pairs.map(([winner, loser], order): MatchView => {
        // The winner isn't always the team that comes first.
        const isSwapped = order % 2 === 1;
        return {
          first: idOf(isSwapped ? loser : winner),
          second: idOf(isSwapped ? winner : loser),
          hour: 13 + order,
          score: isOver(day, moment) ? (isSwapped ? [0, 1] : [1, 0]) : null,
          is_deciding: false,
        };
      }),
      ...(isOver(day, moment) ? decidingGame(day, moment) : []),
    ],
  }));
}

function lines(moment: Moment): readonly TableLine[] {
  const played = DAYS.filter(([day]) => isOver(day, moment)).flatMap(([, pairs]) => pairs);
  return TEAMS.map(({ id }, team) => {
    const last = played.filter((pair) => pair.includes(team)).map(([winner]) => winner === team);
    const won = last.filter(Boolean).length;
    return { team: id, won, lost: last.length - won, last: last.slice(-5) };
  })
    .sort((a, b) => b.won - a.won)
    .map((line, index) => ({ place: index + 1, ...line }));
}

function roundRobin(moment: Moment): RoundRobinView {
  const table = lines(moment);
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
    days: days(moment),
  };
}

const seeds = (moment: Moment) => lines(moment).map(({ team }) => team);

const stages = (moment: Moment): StageView[] => [
  {
    key: "regular",
    name: "Regular season",
    starts: "2027-01-16",
    ends: "2027-02-13",
    every_team: true,
    round_robin: roundRobin(moment),
    bracket: null,
  },
  {
    key: "play_in",
    name: "Play-in",
    starts: "2027-02-17",
    ends: "2027-02-18",
    every_team: false,
    round_robin: null,
    bracket: { matches: playIn(moment, seeds(moment)), facts: PLAY_IN_FACTS },
  },
  {
    key: "playoffs",
    name: "Playoffs",
    starts: "2027-02-19",
    ends: "2027-02-28",
    every_team: false,
    round_robin: null,
    bracket: { matches: playoffs(moment, seeds(moment)), facts: PLAYOFFS_FACTS },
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

/** Another team of the league. */
export function rival(id: string): TeamSummary {
  const team = TEAMS.find((one) => one.id === id);
  if (!team) {
    throw new Error(`${id} isn't in the league`);
  }
  return team;
}

export const LAGOON = tournament("lagoon", "Lagoon League", null);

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
  return {
    ...stage,
    round_robin: round_robin ? { ...round_robin, table: [], days: [] } : null,
    bracket: null,
  };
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

const stageOn = ({ today }: Moment) =>
  stages({ today, isPlayed: false }).find(({ ends }) => ends >= today)?.key ?? "playoffs";

/** The page of the user's league, on a day of its first split. */
export function tournamentPage(moment: Moment): TournamentPage {
  return {
    tournament: LAGOON,
    region: "Brazil",
    teams: Object.fromEntries(TEAMS.map((team) => [team.id, team])),
    yours: TEAM.id,
    today: moment.today,
    splits: [...SPLITS],
    split: CUP.key,
    stages: stages(moment),
    stage: stageOn(moment),
  };
}

/** Only the first tournament has a page. */
export function answerTournament(
  page: TournamentPage,
  wanted: string | null,
  args: { readonly id: string; readonly split: string | null },
): TournamentPage | null {
  if (wanted === "broken") {
    throw new Error("the tournament is broken");
  }
  if (args.id !== LAGOON.id) {
    return null;
  }
  return args.split === SPLIT_1.key
    ? { ...page, split: SPLIT_1.key, stages: page.stages.map(withoutCalendar) }
    : page;
}
