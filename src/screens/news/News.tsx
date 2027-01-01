// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import emptyArena from "../../assets/news/empty.svg?raw";
import type { ArticleList } from "../../bindings";
import { LeadArticle, SmallArticle } from "../../components/news/ArticleCards";
import { ArticlePicture } from "../../components/news/ArticlePicture";
import { Button } from "../../components/ui/Button";
import { PageHeader } from "../../components/ui/PageHeader";
import { EmptyState, ErrorState } from "../../components/ui/States";
import { useArticles } from "../../hooks/useNews";
import { languageOf } from "../../lib/languages";

/** The large one, and four rows of three. */
const FIRST = 13;
const MORE = 12;

/** What the portals wrote, from the newest to the oldest. */
export function News() {
  const { l10n } = useLocalization();
  const [most, setMost] = useState(FIRST);
  const articles = useArticles(languageOf(l10n), most);
  return (
    <div className="@container flex min-w-0 flex-col gap-4">
      <PageHeader title={l10n.getString("place-news")} />
      {articles.data && (
        <Articles
          list={articles.data}
          isLoading={articles.isPlaceholderData}
          onMore={() => setMost(most + MORE)}
        />
      )}
      {articles.isPending && <Loading />}
      {!articles.data && !articles.isPending && (
        <ErrorState
          title={l10n.getString("news-failed")}
          help={l10n.getString("news-failed-help")}
          onRetry={() => articles.refetch()}
        />
      )}
    </div>
  );
}

const GRID = "grid gap-4 @xl:grid-cols-2 @4xl:grid-cols-3";

interface ArticlesProps {
  readonly list: ArticleList;
  readonly isLoading: boolean;
  readonly onMore: () => void;
}

function Articles({ list: { articles, has_more }, isLoading, onMore }: ArticlesProps) {
  const { l10n } = useLocalization();
  const [newest, ...others] = articles;
  if (!newest) {
    return (
      <div className="bg-raised">
        <ArticlePicture
          article={{ drawing: emptyArena, is_mirrored: false, result: null }}
          size="page"
        />
        <div className="px-5 py-2">
          <EmptyState title={l10n.getString("news-none")} help={l10n.getString("news-none-help")} />
        </div>
      </div>
    );
  }
  return (
    <>
      <LeadArticle article={newest} />
      {others.length > 0 && (
        <ul className={GRID}>
          {others.map((article) => (
            <li key={article.number} className="min-w-0">
              <SmallArticle article={article} />
            </li>
          ))}
        </ul>
      )}
      {has_more && (
        <div className="self-center">
          <Button
            label={l10n.getString("news-older")}
            icon="down"
            state={
              isLoading
                ? { status: "busy", label: l10n.getString("app-loading") }
                : { status: "ready" }
            }
            onPress={onMore}
          />
        </div>
      )}
    </>
  );
}

/** The same places as the articles, so nothing jumps when they come. */
function Loading() {
  const { l10n } = useLocalization();
  return (
    <div role="status" className="flex flex-col gap-4">
      <p className="sr-only">{l10n.getString("app-loading")}</p>
      <span aria-hidden="true" className="h-80 bg-active" />
      <span aria-hidden="true" className={GRID}>
        {["first", "second", "third"].map((place) => (
          <span key={place} className="h-64 bg-active" />
        ))}
      </span>
    </div>
  );
}
