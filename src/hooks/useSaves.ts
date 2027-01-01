// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { type BrokenSave, commands, type NotRenamed } from "../bindings";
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

/** Deletes saves for good, and calls `onDeleted` once the list is without them. */
export function useDeleteSaves(onDeleted: () => void) {
  const client = useQueryClient();
  return useMutation<null, BrokenSave, readonly string[]>({
    mutationFn: (ids) => commands.deleteSaves([...ids]),
    onSuccess: onDeleted,
    // Some can be gone even if one stays. The career in progress can be too.
    onSettled: () =>
      Promise.all([client.refetchQueries({ queryKey: SAVES }), refreshCareer(client)]),
  });
}
