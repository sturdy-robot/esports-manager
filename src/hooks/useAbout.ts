// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useQuery } from "@tanstack/react-query";
import { commands } from "../bindings";

/** What the game says about itself. */
export function useAbout() {
  return useQuery({ queryKey: ["about"], queryFn: () => commands.getAbout() });
}
