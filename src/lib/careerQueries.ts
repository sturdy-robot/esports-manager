// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { QueryClient } from "@tanstack/react-query";

export const MATCHES = "matches";
export const INBOX_MESSAGES = "inbox";
export const NEWS_ARTICLES = "news";
export const PLAYERS = "players";

/** What the pages of a career show, besides the career itself. */
const PAGES = ["squad", "tournaments", MATCHES, INBOX_MESSAGES, NEWS_ARTICLES, PLAYERS];

/** Forgets the career before this one, and waits for the new one. */
export async function refreshCareer(client: QueryClient): Promise<void> {
  for (const page of PAGES) {
    client.removeQueries({ queryKey: [page] });
  }
  await client.refetchQueries({ queryKey: ["career"] });
}

/**
 * Waits until the page in view shows the new day. Until then it keeps the old
 * one, so nothing jumps. The other pages forget it.
 */
export async function refreshDay(client: QueryClient): Promise<void> {
  for (const page of PAGES) {
    client.removeQueries({ queryKey: [page], type: "inactive" });
  }
  await client.refetchQueries({ type: "active", predicate: isOfCareer });
}

const isOfCareer = ({ queryKey }: { readonly queryKey: readonly unknown[] }) =>
  ["career", ...PAGES].includes(String(queryKey[0]));
