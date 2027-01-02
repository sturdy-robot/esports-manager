// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type {
  Importance,
  Inbox,
  PlayerMatch,
  PlayerPage,
  Rating,
  SkillLine,
  SkillName,
  Squad,
} from "../bindings";
import { TEAM } from "./team";
import { rival } from "./tournaments";

/** Each skill of a Mid: how good Pavio is at it, and how much it counts. */
const MOBA: readonly (readonly [SkillName, number, Importance])[] = [
  ["laning", 90, "high"],
  ["farming", 84, "medium"],
  ["reflexes", 95, "high"],
  ["accuracy", 93, "high"],
  ["kiting", 81, "medium"],
  ["positioning", 78, "medium"],
  ["improvisation", 88, "low"],
  ["support", 41, "none"],
  ["objective-control", 62, "low"],
  ["game-sense", 89, "high"],
];
const GENERAL: readonly (readonly [SkillName, number, Importance])[] = [
  ["mentality", 72, "medium"],
  ["focus", 86, "medium"],
  ["tilt-resistance", 38, "low"],
  ["communication", 57, "low"],
];

/** The newest comes first. Pavio played well in a defeat. */
const MATCHES: readonly PlayerMatch[] = [
  {
    day: "2027-02-06",
    rival: rival("team:garoa"),
    score: [1, 2],
    kills: 21,
    deaths: 7,
    assists: 15,
    mark: "awesome",
  },
  {
    day: "2027-01-30",
    rival: rival("team:capivara"),
    score: [1, 0],
    kills: 9,
    deaths: 1,
    assists: 5,
    mark: "perfect",
  },
  {
    day: "2027-01-23",
    rival: rival("team:café"),
    score: [1, 0],
    kills: 2,
    deaths: 4,
    assists: 6,
    mark: "bad",
  },
  {
    day: "2027-01-16",
    rival: rival("team:boitatá"),
    score: [1, 0],
    kills: 4,
    deaths: 2,
    assists: 8,
    mark: "good",
  },
];

const most = ({ rating }: SkillLine) => rating.exact ?? rating.range.most;

function skillsOf(rate: (value: number) => Rating) {
  const lines = (skills: typeof MOBA): SkillLine[] =>
    skills.map(([skill, value, counts]) => ({ skill, rating: rate(value), counts }));
  const moba_skills = lines(MOBA);
  const general_skills = lines(GENERAL);
  const best_skills = [...moba_skills, ...general_skills]
    .sort((one, other) => most(other) - most(one))
    .slice(0, 4);
  return { moba_skills, general_skills, best_skills };
}

const PLAYED = {
  form: "good",
  matches: [...MATCHES],
  totals: { played: 4, won: 3, games: [4, 2] },
} as const satisfies Partial<PlayerPage>;
const NOT_PLAYED = {
  form: null,
  matches: [],
  totals: { played: 0, won: 0, games: [0, 0] },
} as const satisfies Partial<PlayerPage>;

/** Someone of another team, whom the user knows a little. */
function rivalPage(id: string, nickname: string): PlayerPage {
  return {
    id,
    nickname,
    full_name: null,
    role: { id: "role:roamer", name: "Roamer" },
    team: rival("team:garoa"),
    age: 22,
    country: "KR",
    languages: [{ code: "ko", level: "native" }],
    ovr: { range: { least: 81, most: 85 } },
    ...skillsOf((value) => ({ range: { least: value - 2, most: value + 2 } })),
    ...PLAYED,
    known: [],
    own: null,
    before: { id: "player:bento", nickname: "Bento" },
    after: null,
  };
}

const RIVALS: Readonly<Record<string, string>> = {
  "player:zeca": "Zeca",
  "player:bento": "Bento",
  "player:brasa": "Brasa",
};

/** With `/?player=new` nobody has played yet, and with `/?player=broken` the save is damaged. */
export function answerPlayer(
  wanted: string | null,
  id: string,
  { squad, inbox }: { readonly squad: Squad; readonly inbox: Inbox },
): PlayerPage | null {
  if (wanted === "broken") {
    throw new Error("the player is broken");
  }
  const team = [...squad.starters, ...squad.substitutes];
  const place = team.findIndex((player) => player.id === id);
  const player = team[place];
  if (!player) {
    const nickname = RIVALS[id];
    return nickname ? rivalPage(id, nickname) : null;
  }
  const beside = (at: number) => {
    const mate = team[at];
    return mate ? { id: mate.id, nickname: mate.nickname } : null;
  };
  const isOfPlayer = (message: Inbox["open"][number]) => message.player.id === id;
  const talks = { open: inbox.open.filter(isOfPlayer), over: inbox.over.filter(isOfPlayer) };
  const isPavio = id === "player:pavio";
  return {
    id,
    nickname: player.nickname,
    full_name: isPavio ? "Paulo Viana" : null,
    role: player.role,
    team: TEAM,
    age: player.age,
    country: "BR",
    languages: [
      { code: "pt", level: "native" },
      { code: "en", level: "basic" },
    ],
    ovr: { exact: player.ovr },
    ...skillsOf((value) => ({ exact: value })),
    ...(isPavio && wanted !== "new" ? PLAYED : NOT_PLAYED),
    known: isPavio ? ["hot-headed", "hard-working"] : [],
    own: { morale: player.morale, trust: "some", talks },
    before: beside(place - 1),
    after: beside(place + 1),
  };
}
