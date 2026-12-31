// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { commands, type NotSaved, type Settings, type SettingsAtStart } from "../bindings";

const KEY = ["settings"];

/**
 * The user's settings, and a way to change them. A change shows at once, and
 * then goes to the file.
 */
export function useSettings() {
  const client = useQueryClient();
  const start = useQuery({
    queryKey: KEY,
    queryFn: () => commands.getSettings(),
    // Only this hook changes them, so the file never has something newer.
    staleTime: Number.POSITIVE_INFINITY,
  });
  const file = useMutation<null, NotSaved, Settings>({
    mutationFn: (settings) => commands.saveSettings(settings),
    // One at a time and in order, so the file ends with the last choice.
    scope: { id: "settings" },
  });

  function replace(now: SettingsAtStart): void {
    client.setQueryData(KEY, now);
  }

  return {
    start,
    notSaved: file.error,
    change(part: Partial<Settings>): void {
      const now = client.getQueryData<SettingsAtStart>(KEY);
      if (now) {
        const settings = { ...now.settings, ...part };
        replace({ ...now, settings });
        file.mutate(settings);
      }
    },
    forgetBroken(): void {
      const now = client.getQueryData<SettingsAtStart>(KEY);
      if (now) {
        replace({ ...now, broken: null });
      }
    },
  };
}
