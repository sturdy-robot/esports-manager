// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import type { SavedCareer } from "../../bindings";
import { useCanMoveSaves, useExportSave, useImportSave } from "../../hooks/useSaves";
import { gameDay } from "../../lib/dates";
import type { FileNews } from "./FileNote";
import type { Chosen, Row } from "./groups";

/** What the page can do with files. */
export interface SaveFiles {
  readonly news: FileNews | undefined;
  readonly isImporting: boolean;
  readonly isExporting: boolean;
  readonly importSave: () => void;
  readonly exportSave: (career: SavedCareer | undefined, row: Row) => void;
}

/** Export and import, or nothing where the game can't choose files. */
export function useSaveFiles(onImported: (chosen: Chosen) => void): SaveFiles | undefined {
  const { l10n } = useLocalization();
  const canMove = useCanMoveSaves();
  const [news, setNews] = useState<FileNews>();
  const exporting = useExportSave();
  const importing = useImportSave();
  if (!canMove) {
    return undefined;
  }

  function importSave(): void {
    setNews(undefined);
    importing.mutate(l10n.getString("saves-import"), {
      onSuccess: (answer) => {
        if (!answer) {
          return;
        }
        setNews({ what: "imported", answer });
        if ("done" in answer.result) {
          const { career, save } = answer.result.done;
          onImported({ group: career, row: save });
        }
      },
    });
  }

  function exportSave(career: SavedCareer | undefined, row: Row): void {
    setNews(undefined);
    const name =
      career && row.save
        ? l10n.getString("save-file-name", {
            coach: career.coach,
            team: career.team.name,
            day: gameDay(row.save.today),
          })
        : row.id.replace(/\.sqlite$/, "");
    exporting.mutate(
      { id: row.id, title: l10n.getString("save-export-title"), name },
      {
        onSuccess: (file) => file !== null && setNews({ what: "exported", file }),
        onError: (reason) => setNews({ what: "not-exported", reason }),
      },
    );
  }

  return {
    news,
    isImporting: importing.isPending,
    isExporting: exporting.isPending,
    importSave,
    exportSave,
  };
}
