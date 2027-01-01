// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { ArticleCard } from "../../bindings";
import { articleAddress, open } from "../../lib/address";
import { Button } from "../ui/Button";
import { ArticlePicture } from "./ArticlePicture";
import { Byline } from "./Byline";

interface ArticleProps {
  readonly article: ArticleCard;
}

/** The newest article, larger than the others. */
export function LeadArticle({ article }: ArticleProps) {
  const { l10n } = useLocalization();
  return (
    <article className="flex min-w-0 flex-col bg-raised @3xl:grid @3xl:grid-cols-[3fr_2fr]">
      <ArticlePicture article={article} size="lead" />
      <div className="flex min-w-0 flex-col items-start justify-center gap-3 px-4 py-5 md:px-6">
        <h2 className="max-w-full break-words font-semibold text-name @3xl:text-page">
          {article.headline}
        </h2>
        <p className="max-w-full break-words">{article.summary}</p>
        <Button
          label={l10n.getString("article-read")}
          icon="continue"
          onPress={() => open(articleAddress(article.number))}
        />
        <Byline article={article} />
      </div>
    </article>
  );
}

/** An article in the grid. Pressing anywhere on it opens it. */
export function SmallArticle({ article }: ArticleProps) {
  return (
    <article className="relative flex h-full min-w-0 flex-col bg-raised hover:bg-active">
      <ArticlePicture article={article} size="card" />
      <div className="flex min-w-0 grow flex-col gap-1 px-4.5 pt-1.5 pb-4">
        <h2 className="min-w-0 font-semibold text-card">
          <a
            href={articleAddress(article.number)}
            className="inline-flex min-h-11 max-w-full items-center after:absolute after:inset-0 hover:underline"
          >
            <span className="min-w-0 break-words">{article.headline}</span>
          </a>
        </h2>
        <p className="break-words text-muted">{article.summary}</p>
        <div className="mt-auto pt-2">
          <Byline article={article} />
        </div>
      </div>
    </article>
  );
}
