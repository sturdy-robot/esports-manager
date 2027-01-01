// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { ArticleCard } from "../../bindings";
import { useCareer } from "../../hooks/useCareer";
import { gameDay, newsDay } from "../../lib/dates";
import { Crest } from "../ui/Crest";

interface BylineProps {
  readonly article: Pick<ArticleCard, "portal" | "day">;
  /** With the whole date, as on the article's own page. */
  readonly isFull?: boolean;
}

/** Who wrote an article, and when. */
export function Byline({ article: { portal, day }, isFull = false }: BylineProps) {
  const { l10n } = useLocalization();
  const today = useCareer().data?.today ?? day;
  return (
    <p className="flex flex-wrap items-center gap-x-2 text-label">
      <Crest logo={portal.logo} size="tiny" />
      <span className="min-w-0 break-words font-medium">{portal.name}</span>
      <span className="text-muted first-letter:uppercase">
        {isFull
          ? l10n.getString("article-date", { day: gameDay(day) })
          : l10n.getString("article-day", newsDay(day, today))}
      </span>
    </p>
  );
}
