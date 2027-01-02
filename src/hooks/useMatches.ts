// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useQuery } from "@tanstack/react-query";
import { commands } from "../bindings";
import { MATCHES } from "../lib/careerQueries";

/** The next match of the user's team, or `null` without one. */
export function useNextMatch() {
  return useQuery({ queryKey: [MATCHES, "next"], queryFn: () => commands.getNextMatch() });
}

/** Today's matches of the user's team, in order. There is a second one after a tie. */
export function useMatchesToday() {
  return useQuery({ queryKey: [MATCHES, "today"], queryFn: () => commands.getMatchesToday() });
}
