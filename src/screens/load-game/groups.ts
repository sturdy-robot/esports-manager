// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactLocalization } from "@fluent/react";
import type { SavedCareer, SavedGame, SavedGames, SaveTitle } from "../../bindings";

/** One row of the list of saves. */
export interface Row {
  readonly id: string;
  /** Nothing, if the game can't tell what the save is. */
  readonly save: SavedGame | undefined;
  /** Why it can't be read, in English. */
  readonly problem: string | undefined;
}

/** The saves of one career, or the ones that can't be read. */
export interface Group {
  readonly id: string;
  readonly career: SavedCareer | undefined;
  readonly rows: readonly Row[];
}

/** What the user picked, by id. It can be gone by now. */
export interface Chosen {
  readonly group?: string;
  readonly row?: string;
}

/** What went wrong with the saves that the user tried to load, by their id. */
export type Problems = Readonly<Record<string, string>>;

export function groupsOf(games: SavedGames, problems: Problems): readonly Group[] {
  const careers = games.careers.map((career) => ({
    id: career.id,
    career,
    rows: career.saves.map((save) => ({ id: save.id, save, problem: problems[save.id] })),
  }));
  const unreadable = games.unreadable.map(({ id, detail }) => ({
    id,
    save: undefined,
    problem: detail,
  }));
  const rest = { id: "unreadable", career: undefined, rows: unreadable };
  return unreadable.length > 0 ? [...careers, rest] : careers;
}

/** What a save is called. Without its name, the file's own has to do. */
export function rowName(l10n: ReactLocalization, { id, save }: Row): string {
  return save ? titleText(l10n, save.title) : id;
}

export function titleText(l10n: ReactLocalization, title: SaveTitle): string {
  switch (title) {
    case "first_day":
      return l10n.getString("save-first-day");
    case "automatic":
      return l10n.getString("save-automatic");
    default:
      return title.own;
  }
}
