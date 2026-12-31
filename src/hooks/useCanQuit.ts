// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useQuery } from "@tanstack/react-query";
import { commands } from "../bindings";

/** Whether the game can close itself. On a phone, the system does that. */
export function useCanQuit(): boolean {
  const { data } = useQuery({ queryKey: ["can-quit"], queryFn: () => commands.canQuit() });
  return data ?? false;
}
