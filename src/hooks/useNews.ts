// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { commands } from "../bindings";
import { NEWS_ARTICLES } from "../lib/careerQueries";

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
