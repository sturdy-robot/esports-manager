// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useQuery } from "@tanstack/react-query";
import { commands } from "../bindings";
import { PLAYERS } from "../lib/careerQueries";

/** One player, or `null` if the career has none with this id. */
export function usePlayer(id: string) {
  return useQuery({ queryKey: [PLAYERS, id], queryFn: () => commands.getPlayer(id) });
}
