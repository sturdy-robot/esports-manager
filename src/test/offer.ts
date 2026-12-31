// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { HiddenOvr, Offer, RoleSummary, StarterOffer, TeamOffer } from "../bindings";
import { TEAM } from "./team";

/** The close range is in the middle of the usual one. */
function hidden(least: number): HiddenOvr {
  return {
    usual: { least, most: least + 4 },
    close: { least: least + 1, most: least + 3 },
  };
}

function starter(nickname: string, role: RoleSummary, least: number): StarterOffer {
  const ovr = hidden(least);
  return { id: `player:${nickname.toLowerCase()}`, nickname, role, ovr };
}

function team(id: string, name: string, ovr: HiddenOvr | null): TeamOffer {
  return { team: { id: `team:${id}`, name, logo: null }, ovr, starters: [] };
}

function numbered(start: string, count: number): string[] {
  return Array.from({ length: count }, (_, place) => `${start}${place + 1}`);
}

/** Our world, and what a mod could add: a region, a background and a role. */
export const OFFER: Offer = {
  packages: [{ id: "package:base", title: "Base world", licence: "GPL-3.0-or-later" }],
  season_start: "2027-01-04",
  roster_start: "2026-11-16",
  longest_name: 40,
  pictures: [...numbered("picture:coach_", 20), ...numbered("picture:silhouette_", 5)],
  countries: [
    "AR",
    "BR",
    "DE",
    "GB-ENG",
    "GB-NIR",
    "GB-SCT",
    "GB-WLS",
    "HK",
    "JP",
    "KR",
    "MX",
    "NP",
    "US",
  ],
  backgrounds: [
    {
      id: "background:analyst",
      name: "In English only",
      about: "In English only.",
      effects: ["close_rival_ranges"],
    },
    {
      id: "background:assistant_coach",
      name: "In English only",
      about: "In English only.",
      effects: [],
    },
    { id: "background:caster", name: "In English only", about: "In English only.", effects: [] },
    {
      id: "background:former_pro",
      name: "In English only",
      about: "In English only.",
      effects: [],
    },
    { id: "background:new_face", name: "In English only", about: "In English only.", effects: [] },
    {
      id: "background:solo_queue_legend",
      name: "In English only",
      about: "In English only.",
      effects: [],
    },
    { id: "background:streamer", name: "In English only", about: "In English only.", effects: [] },
    {
      id: "background:chess",
      name: "Chess coach",
      about: "You taught openings at a school.",
      effects: [],
    },
  ],
  regions: [
    {
      id: "region:brazil",
      name: "Brazil",
      teams: [
        {
          team: TEAM,
          ovr: hidden(79),
          starters: [
            starter("Tijolo", { id: "role:top", name: "Top" }, 76),
            starter("Pavio", { id: "role:mid", name: "Mid" }, 84),
            starter("Pipa", { id: "role:roamer", name: "Roamer" }, 62),
          ],
        },
        team("garoa", "Garoa", hidden(73)),
      ],
    },
    { id: "region:oceania", name: "Oceania", teams: [team("canguru", "Canguru", null)] },
  ],
};
