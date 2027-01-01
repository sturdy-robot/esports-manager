// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { commands } from "../bindings";

/** Every tournament, or `null` outside a career. */
export function useTournaments() {
  return useQuery({ queryKey: ["tournaments"], queryFn: () => commands.getTournaments() });
}

/** One split of a tournament. Without a key, it is the one in progress. */
export function useTournament(id: string, split: string | null) {
  return useQuery({
    queryKey: ["tournaments", id, split],
    queryFn: () => commands.getTournament(id, split),
    // The split before stays until the next one is there, so nothing jumps.
    placeholderData: keepPreviousData,
  });
}
