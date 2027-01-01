// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useMutation, useQueryClient } from "@tanstack/react-query";
import { type Choices, commands, type NotStarted } from "../bindings";
import { refreshCareer } from "../lib/careerQueries";

/** Starts a career, and calls `onStarted` once the pages can show it. */
export function useStartCareer(onStarted: () => void) {
  const client = useQueryClient();
  return useMutation<null, NotStarted, Choices>({
    mutationFn: (choices) => commands.startCareer(choices),
    onSuccess: async () => {
      await refreshCareer(client);
      onStarted();
    },
  });
}
