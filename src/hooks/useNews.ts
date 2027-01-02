// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { keepPreviousData, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { type Approach, commands, type NotMoved, type Stand } from "../bindings";
import { NEWS_ARTICLES, refreshDay } from "../lib/careerQueries";

/** The newest articles in a language, or `null` outside a career. */
export function useArticles(language: string, most: number) {
  return useQuery({
    queryKey: [NEWS_ARTICLES, "list", language, most],
    queryFn: () => commands.getArticles(language, most),
    // The ones in view stay until the older ones are there, so nothing jumps.
    placeholderData: keepPreviousData,
  });
}

/** One article in a language, or `null` if the career doesn't have it. */
export function useArticle(number: number, language: string) {
  return useQuery({
    queryKey: [NEWS_ARTICLES, "one", language, number],
    queryFn: () => commands.getArticle(number, language),
  });
}

/** Talks to the user's player about this article. It is busy until the page shows what came of it. */
export function useTalkAbout(number: number) {
  const client = useQueryClient();
  return useMutation<null, NotMoved, Approach>({
    mutationFn: (approach) => commands.talkAboutArticle(number, approach),
    onSuccess: () => refreshDay(client),
  });
}

/** Tells the user's player what the user thinks of what they said in this article. */
export function useStand(number: number) {
  const client = useQueryClient();
  return useMutation<null, NotMoved, Stand>({
    mutationFn: (stand) => commands.standByPlayer(number, stand),
    onSuccess: () => refreshDay(client),
  });
}
