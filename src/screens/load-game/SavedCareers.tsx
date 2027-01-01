// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import { useState } from "react";
import type { SavedGames } from "../../bindings";
import { MenuFrame, type MenuFrameProps } from "../../components/MenuFrame";
import { Button } from "../../components/ui/Button";
import { useLoadSave } from "../../hooks/useSaves";
import { CareerChoice } from "./CareerChoice";
import { DeleteQuestion } from "./DeleteQuestion";
import { FileNote } from "./FileNote";
import { type Chosen, type Group, groupsOf, type Problems, type Row } from "./groups";
import { ImportButton } from "./ImportButton";
import { RenameQuestion } from "./RenameQuestion";
import { SaveChoice } from "./SaveChoice";
import type { SaveFiles } from "./useSaveFiles";

interface SavedCareersProps {
  readonly frame: Omit<MenuFrameProps, "children">;
  readonly games: SavedGames;
  /** Nothing where the game can't choose files. */
  readonly files: SaveFiles | undefined;
  readonly chosen: Chosen;
  readonly onChoose: (chosen: Chosen) => void;
  readonly onLoaded: () => void;
}

/** What a question is about. It stays the same when the list changes. */
interface Asked {
  readonly what: "rename" | "delete" | "delete-career";
  readonly group: Group;
  readonly row: Row;
}

/** The careers on one side, and the saves of the chosen one on the other. */
export function SavedCareers({
  frame,
  games,
  files,
  chosen,
  onChoose,
  onLoaded,
}: SavedCareersProps) {
  const { l10n } = useLocalization();
  const [problems, setProblems] = useState<Problems>({});
  const [asked, setAsked] = useState<Asked>();
  const loading = useLoadSave(onLoaded);

  const groups = groupsOf(games, problems);
  // What was chosen can be gone, and then the newest one takes its place.
  const group = groups.find(({ id }) => id === chosen.group) ?? groups[0];
  const row = group?.rows.find(({ id }) => id === chosen.row) ?? group?.rows[0];
  if (!group || !row) {
    return null;
  }
  const ask = (what: Asked["what"]) => setAsked({ what, group, row });
  const load = () =>
    loading.mutate(row.id, {
      onError: ({ detail }) => setProblems((known) => ({ ...known, [row.id]: detail })),
    });

  return (
    <MenuFrame
      {...frame}
      footer={
        <span className="flex gap-3 max-md:*:flex-1 md:ms-auto">
          {files && <ImportButton files={files} label={l10n.getString("save-import")} />}
          <Button
            kind="main"
            icon="resume"
            label={l10n.getString("save-load")}
            onPress={load}
            state={loadState(l10n, row, loading.isPending)}
          />
        </span>
      }
    >
      <FileNote news={files?.news} games={games} />
      <div className="grid items-start gap-6 md:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
        <section className="flex min-w-0 flex-col gap-2">
          <CareerChoice groups={groups} group={group} onChange={(id) => onChoose({ group: id })} />
          {group.career && (
            <span className="max-md:hidden">
              <DeleteCareerButton onPress={() => ask("delete-career")} />
            </span>
          )}
        </section>
        <section className="flex min-w-0 flex-col gap-2">
          <SaveChoice
            group={group}
            row={row}
            onChange={(id) => onChoose({ group: group.id, row: id })}
            files={files}
            onRename={() => ask("rename")}
            onDelete={() => ask("delete")}
          />
          {group.career && (
            <span className="md:hidden">
              <DeleteCareerButton onPress={() => ask("delete-career")} />
            </span>
          )}
        </section>
      </div>
      <Asking asked={asked} longest={games.longest_name} onClose={() => setAsked(undefined)} />
    </MenuFrame>
  );
}

function loadState(l10n: ReactLocalization, row: Row, isLoading: boolean) {
  if (row.problem !== undefined) {
    return { status: "unavailable", reason: l10n.getString("save-broken") } as const;
  }
  return isLoading
    ? ({ status: "busy", label: l10n.getString("save-loading") } as const)
    : ({ status: "ready" } as const);
}

function DeleteCareerButton({ onPress }: { readonly onPress: () => void }) {
  const { l10n } = useLocalization();
  return (
    <Button
      kind="quiet"
      icon="delete"
      label={l10n.getString("save-delete-career")}
      onPress={onPress}
    />
  );
}

interface AskingProps {
  readonly asked: Asked | undefined;
  readonly longest: number;
  readonly onClose: () => void;
}

function Asking({ asked, longest, onClose }: AskingProps) {
  if (!asked) {
    return null;
  }
  const { what, group, row } = asked;
  switch (what) {
    case "rename":
      return <RenameQuestion row={row} longest={longest} onClose={onClose} />;
    case "delete":
      return <DeleteQuestion group={group} rows={[row]} onClose={onClose} />;
    default:
      return <DeleteQuestion group={group} rows={group.rows} isCareer onClose={onClose} />;
  }
}
