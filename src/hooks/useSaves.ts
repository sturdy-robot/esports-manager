// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  type BrokenSave,
  commands,
  type ImportAnswer,
  type NotExported,
  type NotRenamed,
} from "../bindings";
import { refreshCareer } from "../lib/careerQueries";

const SAVES = ["saves"];

/** Every career and its saves. */
export function useSavedGames() {
  return useQuery({
    queryKey: SAVES,
    queryFn: () => commands.getSavedGames(),
    // A career that begins adds one, so an old answer is never right.
    gcTime: 0,
  });
}

/** Makes a save the career in progress, and then calls `onLoaded`. */
export function useLoadSave(onLoaded: () => void) {
  const client = useQueryClient();
  return useMutation<null, BrokenSave, string>({
    mutationFn: (id) => commands.loadSave(id),
    onSuccess: async () => {
      await refreshCareer(client);
      onLoaded();
    },
  });
}

/** Names a save, and calls `onRenamed` once the list shows it. */
export function useRenameSave(onRenamed: () => void) {
  const client = useQueryClient();
  return useMutation<null, NotRenamed, { readonly id: string; readonly name: string }>({
    mutationFn: ({ id, name }) => commands.renameSave(id, name),
    onSuccess: async () => {
      await client.refetchQueries({ queryKey: SAVES });
      onRenamed();
    },
  });
}

/** Deletes saves for good. It is busy until the list is without them. */
export function useDeleteSaves() {
  const client = useQueryClient();
  return useMutation<null, BrokenSave, readonly string[]>({
    mutationFn: (ids) => commands.deleteSaves([...ids]),
    // Some can be gone even if one stays. The career in progress can be too.
    onSettled: () =>
      Promise.all([client.refetchQueries({ queryKey: SAVES }), refreshCareer(client)]),
  });
}

/** Whether the game can show the windows that choose a file. */
export function useCanMoveSaves(): boolean {
  const { data } = useQuery({
    queryKey: ["can-move-saves"],
    queryFn: () => commands.canMoveSaves(),
    staleTime: Number.POSITIVE_INFINITY,
  });
  return data ?? false;
}

interface ExportWords {
  readonly id: string;
  /** The title of the window. */
  readonly title: string;
  /** The name that the file gets, unless the user changes it. */
  readonly name: string;
}

/** Copies a save to a file. The answer is its name, or `null` after a cancel. */
export function useExportSave() {
  return useMutation<string | null, NotExported, ExportWords>({
    mutationFn: ({ id, title, name }) => commands.exportSave(id, title, name),
  });
}

/** Copies a save from a file. The answer is `null` after a cancel. */
export function useImportSave() {
  const client = useQueryClient();
  return useMutation<ImportAnswer | null, Error, string>({
    mutationFn: (title) => commands.importSave(title),
    // Without a career in progress, the new save becomes it.
    onSuccess: () =>
      Promise.all([client.refetchQueries({ queryKey: SAVES }), refreshCareer(client)]),
  });
}
