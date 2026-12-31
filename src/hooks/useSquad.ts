// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useQuery } from "@tanstack/react-query";
import { commands } from "../bindings";

/** The user's own team, or `null` outside a career. */
export function useSquad() {
  return useQuery({ queryKey: ["squad"], queryFn: () => commands.getSquad() });
}
