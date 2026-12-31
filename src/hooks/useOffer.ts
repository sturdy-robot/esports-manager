// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useQuery } from "@tanstack/react-query";
import { commands } from "../bindings";

/** Everything that New Game shows. Someone may be editing the world, so it is read each time. */
export function useOffer() {
  return useQuery({ queryKey: ["offer"], queryFn: () => commands.getOffer(), gcTime: 0 });
}
