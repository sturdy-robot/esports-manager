// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { SavedCareer, SavedGame, SavedGames, SaveTitle } from "../bindings";
import { TEAM } from "./team";

/** In seconds, from a time in Brazil. */
const at = (time: string) => Date.parse(`${time}:00-03:00`) / 1000;

function save(id: string, title: SaveTitle, today: string, made: string): SavedGame {
  return { id, title, today, made: at(made) };
}

const BASE = { id: "package:base", title: "Base world", version: "0.1.0", is_installed: true };
const MOD = { id: "package:golden", title: "Golden Age", version: "1.2.0", is_installed: false };

const CAREERS: readonly SavedCareer[] = [
  {
    id: "1",
    coach: "Rafa Moraes",
    team: TEAM,
    world: [BASE],
    saves: [
      save("newest", "automatic", "2027-02-10", "2026-12-30T22:41"),
      save("damaged", "automatic", "2027-02-09", "2026-12-30T22:20"),
      save("before", { own: "Before FURADA" }, "2027-01-29", "2026-12-28T20:00"),
      save("first", "first_day", "2027-01-04", "2025-12-26T20:00"),
    ],
  },
  {
    id: "2",
    coach: "Lia Prado",
    team: { id: "team:lowd", name: "LOWD", logo: null },
    world: [MOD],
    saves: [save("lia", "first_day", "2027-01-04", "2026-12-20T20:00")],
  },
];

const UNREADABLE = { id: "00ff-5.sqlite", detail: "`00ff-5.sqlite` is from another version" };

/** What a test deletes or renames stays so until the page reloads. */
export class SavesStandIn {
  private careers = CAREERS;
  private unreadable = [UNREADABLE];
  /** With `/?saves=stuck`, deleting fails once. */
  private isStuck: boolean;

  constructor(private readonly variant: string | null) {
    this.isStuck = variant === "stuck";
  }

  list(): SavedGames {
    if (this.variant === "broken") {
      throw new Error("the folder is broken");
    }
    const isEmpty = this.variant === "none";
    return {
      careers: isEmpty ? [] : [...this.careers],
      unreadable: this.variant === "unreadable" ? this.unreadable : [],
      longest_name: 40,
    };
  }

  load(id: string): null {
    if (id === "damaged") {
      throw { detail: "`0` can't be the skill of player:pavio" };
    }
    sessionStorage.setItem("loaded", id);
    return null;
  }

  rename(id: string, name: string): null {
    if (name.trim() === "") {
      throw "bad_name";
    }
    if (name === "full") {
      throw "full";
    }
    this.change((saves) =>
      saves.map((one) => (one.id === id ? { ...one, title: { own: name.trim() } } : one)),
    );
    return null;
  }

  delete(ids: readonly string[]): null {
    if (this.isStuck) {
      this.isStuck = false;
      throw { detail: "can't delete it" };
    }
    sessionStorage.setItem("deleted", ids.join(" "));
    this.change((saves) => saves.filter((one) => !ids.includes(one.id)));
    this.unreadable = this.unreadable.filter((one) => !ids.includes(one.id));
    return null;
  }

  private change(edit: (saves: readonly SavedGame[]) => SavedGame[]): void {
    this.careers = this.careers
      .map((career) => ({ ...career, saves: edit(career.saves) }))
      .filter((career) => career.saves.length > 0);
  }
}
