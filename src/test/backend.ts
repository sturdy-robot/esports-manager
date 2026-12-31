// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { mockIPC } from "@tauri-apps/api/mocks";
import type { About, Career, RoleSummary, Squad, SquadPlayer } from "../bindings";

const about: About = { version: "1.2.3" };

function player(nickname: string, role: RoleSummary, age: number, ovr: number): SquadPlayer {
  return { id: `player:${nickname.toLowerCase()}`, nickname, role, age, ovr };
}

const career: Career = {
  team: { id: "team:jacare", name: "Jacaré Esports" },
  today: "2027-02-10",
};

const MID = { id: "role:mid", name: "Mid" };

const squad: Squad = {
  starters: [
    player("Tijolo", { id: "role:top", name: "Top" }, 24, 78),
    player("Pavio", MID, 20, 91),
    player("Pipa", { id: "role:roamer", name: "Roamer" }, 21, 66),
  ],
  substitutes: [player("Faísca", MID, 17, 55)],
  average_age: 20.5,
};

/** A page asks for another answer in its address, such as `/?squad=none`. */
const wanted = (what: string) => new URLSearchParams(window.location.search).get(what);

function answerSquad(): Squad | null {
  switch (wanted("squad")) {
    case "none":
      return null;
    case "empty":
      return { ...squad, starters: [], substitutes: [], average_age: null };
    case "broken":
      throw new Error("the squad is broken");
    default:
      return squad;
  }
}

/** Stands in for the Rust side in browser tests. */
export function answerCommands(): void {
  mockIPC((command) => {
    switch (command) {
      case "get_about":
        return about;
      case "get_career":
        return wanted("career") === "none" ? null : career;
      case "get_squad":
        return answerSquad();
      default:
        throw new Error(`no answer for ${command}`);
    }
  });
}
