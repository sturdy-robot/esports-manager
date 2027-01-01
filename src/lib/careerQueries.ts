// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { QueryClient } from "@tanstack/react-query";

/** Forgets the career before this one, and waits for the new one. */
export async function refreshCareer(client: QueryClient): Promise<void> {
  client.removeQueries({ queryKey: ["squad"] });
  client.removeQueries({ queryKey: ["tournaments"] });
  await client.refetchQueries({ queryKey: ["career"] });
}
