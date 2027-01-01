// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type {
  ImportAnswer,
  NotExported,
  NotImported,
  SavedCareer,
  SavedGame,
  SavedGames,
  SaveTitle,
} from "../bindings";
import { TEAM } from "./team";

/** In seconds, from a time in Brazil. */
const at = (time: string) => Date.parse(`${time}:00-03:00`) / 1000;

function save(id: string, title: SaveTitle, today: string, made: string): SavedGame {
  return { id, title, today, made: at(made) };
}

const BASE = { id: "package:base", title: "Base world", version: "0.1.0", is_installed: true };
const MOD = { id: "package:golden", title: "Golden Age", version: "1.2.0", is_installed: false };

const LIA: SavedCareer = {
  id: "2",
  coach: "Lia Prado",
  team: { id: "team:lowd", name: "LOWD", logo: null },
  world: [MOD],
  saves: [save("lia", "first_day", "2027-01-04", "2026-12-20T20:00")],
};
/** The save in the file that the user imports. */
const FINAL = save("final", { own: "After the final" }, "2027-06-12", "2026-12-31T10:12");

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
  LIA,
];

const UNREADABLE = { id: "00ff-5.sqlite", detail: "`00ff-5.sqlite` is from another version" };

/** What goes wrong with a file when the address has `?files=` and one of these. */
const EXPORT_PROBLEMS: readonly NotExported[] = ["own_folder", "full", "refused"];
const IMPORT_PROBLEMS: Readonly<Record<string, NotImported>> = {
  not_a_save: "not_a_save",
  newer: "newer",
  other_version: "other_version",
  damaged: { damaged: { detail: "`0` can't be the skill of player:pavio" } },
  full: "full",
  refused: "refused",
};

/** What a test deletes or renames stays so until the page reloads. */
export class SavesStandIn {
  private careers: readonly SavedCareer[];
  private unreadable = [UNREADABLE];
  /** With `/?saves=stuck`, deleting fails once. */
  private isStuck: boolean;

  /** The second variant is about files: none, cancel, already or a problem. */
  constructor(
    private readonly variant: string | null,
    private readonly files: string | null,
  ) {
    this.careers = variant === "none" ? [] : CAREERS;
    this.isStuck = variant === "stuck";
  }

  list(): SavedGames {
    if (this.variant === "broken") {
      throw new Error("the folder is broken");
    }
    return {
      careers: [...this.careers],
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

  canMove(): boolean {
    return this.files !== "none";
  }

  export(id: string, name: string): string | null {
    const problem = EXPORT_PROBLEMS.find((one) => one === this.files);
    if (problem) {
      throw problem;
    }
    sessionStorage.setItem("exported", `${id}: ${name}`);
    return this.files === "cancel" ? null : "Rafa.sqlite";
  }

  import(): ImportAnswer | null {
    if (this.files === "cancel") {
      return null;
    }
    const file = "final.sqlite";
    const problem = IMPORT_PROBLEMS[this.files ?? ""];
    if (problem) {
      return { file, result: { failed: problem } };
    }
    if (this.files === "already") {
      return { file, result: { done: { career: "1", save: "before", is_new: false } } };
    }
    const others = this.careers.filter(({ id }) => id !== LIA.id);
    const saves = [FINAL, ...(others.length > 0 ? LIA.saves : [])];
    this.careers = [{ ...LIA, saves }, ...others];
    return { file, result: { done: { career: LIA.id, save: FINAL.id, is_new: true } } };
  }

  private change(edit: (saves: readonly SavedGame[]) => SavedGame[]): void {
    this.careers = this.careers
      .map((career) => ({ ...career, saves: edit(career.saves) }))
      .filter((career) => career.saves.length > 0);
  }
}
