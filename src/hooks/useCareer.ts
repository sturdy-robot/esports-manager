// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useQuery } from "@tanstack/react-query";
import { commands } from "../bindings";

/** The career in progress, or `null` outside one. */
export function useCareer() {
  return useQuery({ queryKey: ["career"], queryFn: () => commands.getCareer() });
}
