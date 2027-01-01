// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import { useEffect, useRef } from "react";
import type { ImportAnswer, NotExported, NotImported, SavedGames } from "../../bindings";
import { Note } from "../../components/ui/Note";
import { titleText } from "./groups";

/** How the last export or import went. */
export type FileNews =
  | { readonly what: "exported"; readonly file: string }
  | { readonly what: "not-exported"; readonly reason: NotExported }
  | { readonly what: "imported"; readonly answer: ImportAnswer };

interface FileNoteProps {
  readonly news: FileNews | undefined;
  readonly games: SavedGames;
}

export function FileNote({ news, games }: FileNoteProps) {
  const { l10n } = useLocalization();
  const place = useRef<HTMLDivElement>(null);
  // In a small window, the button can be far below the note.
  useEffect(() => {
    if (news) {
      place.current?.scrollIntoView({ block: "center" });
    }
  }, [news]);
  const words = news && wordsOf(l10n, news, games);
  // It is always here, because screen readers only announce changes inside it.
  return (
    <div ref={place} aria-live="polite" className="empty:sr-only">
      {words && <Note {...words} />}
    </div>
  );
}

interface Words {
  readonly kind: "done" | "error";
  readonly text: string;
  readonly detail?: string;
}

function wordsOf(l10n: ReactLocalization, news: FileNews, games: SavedGames): Words | undefined {
  switch (news.what) {
    case "exported":
      return { kind: "done", text: l10n.getString("save-exported", { file: news.file }) };
    case "not-exported":
      return { kind: "error", text: exportProblem(l10n, news.reason) };
    default:
      return importWords(l10n, news.answer, games);
  }
}

function importWords(
  l10n: ReactLocalization,
  answer: ImportAnswer,
  games: SavedGames,
): Words | undefined {
  const { file, result } = answer;
  if ("failed" in result) {
    const reason = result.failed;
    return {
      kind: "error",
      text: importProblem(l10n, reason, file),
      ...(typeof reason === "object" && reason.damaged),
    };
  }
  const career = games.careers.find(({ id }) => id === result.done.career);
  const save = career?.saves.find(({ id }) => id === result.done.save);
  if (!career || !save) {
    // The user has deleted it since.
    return undefined;
  }
  const words = { name: titleText(l10n, save.title), coach: career.coach };
  return {
    kind: "done",
    text: result.done.is_new
      ? l10n.getString("save-imported", words)
      : l10n.getString("save-import-already", words),
  };
}

function exportProblem(l10n: ReactLocalization, reason: NotExported): string {
  switch (reason) {
    case "own_folder":
      return l10n.getString("save-export-own-folder");
    case "full":
      return l10n.getString("save-export-full");
    default:
      return l10n.getString("save-export-refused");
  }
}

function importProblem(l10n: ReactLocalization, reason: NotImported, file: string): string {
  switch (reason) {
    case "not_a_save":
      return l10n.getString("save-import-not-a-save", { file });
    case "newer":
      return l10n.getString("save-import-newer", { file });
    case "other_version":
      return l10n.getString("save-import-other-version", { file });
    case "full":
      return l10n.getString("save-import-full");
    case "refused":
      return l10n.getString("save-import-refused", { file });
    default:
      return l10n.getString("save-import-damaged", { file });
  }
}
