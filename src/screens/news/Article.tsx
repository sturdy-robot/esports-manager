// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { ArticleCard, ArticlePage, Word } from "../../bindings";
import { ArticlePicture, Scene } from "../../components/news/ArticlePicture";
import { Byline } from "../../components/news/Byline";
import { BackLink } from "../../components/ui/BackLink";
import { Card } from "../../components/ui/Card";
import { Crest } from "../../components/ui/Crest";
import { PageHeader } from "../../components/ui/PageHeader";
import { EmptyState, ErrorState, LoadingState } from "../../components/ui/States";
import { useArticle } from "../../hooks/useNews";
import { articleAddress, NEWS, tournamentAddress } from "../../lib/address";
import { languageOf } from "../../lib/languages";

/** One article, with more from the same portal beside it. */
export function Article({ number }: { readonly number: number }) {
  const { l10n } = useLocalization();
  const article = useArticle(number, languageOf(l10n));
  const { card, body = [], more = [] } = article.data ?? {};
  const news = l10n.getString("place-news");
  return (
    <div className="@container flex min-w-0 flex-col gap-4">
      <BackLink label={news} href={NEWS} />
      <div
        className={`grid items-start gap-4 ${more.length > 0 ? "@4xl:grid-cols-[minmax(0,3fr)_minmax(0,1fr)]" : ""}`}
      >
        <article className="min-w-0 bg-raised">
          {card && <ArticlePicture article={card} size="page" />}
          <div className="flex max-w-3xl flex-col gap-4 px-4 py-6 md:px-7">
            {/* One title from the start, so it keeps the focus while the article loads. */}
            <PageHeader title={card?.headline ?? news} />
            {card && <Byline article={card} isFull />}
            <Body body={body} />
            {article.isPending && <LoadingState rows={5} />}
            {article.data === null && (
              <EmptyState
                title={l10n.getString("article-unknown")}
                help={l10n.getString("article-unknown-help")}
              />
            )}
            {article.isError && (
              <ErrorState
                title={l10n.getString("news-failed")}
                help={l10n.getString("news-failed-help")}
                onRetry={() => article.refetch()}
              />
            )}
          </div>
        </article>
        {card && more.length > 0 && (
          <Card title={l10n.getString("article-more", { portal: card.portal.name })}>
            <ul className="flex flex-col gap-2">
              {more.map((other) => (
                <li key={other.number}>
                  <Other article={other} />
                </li>
              ))}
            </ul>
          </Card>
        )}
      </div>
    </div>
  );
}

function Body({ body }: Pick<ArticlePage, "body">) {
  return paragraphs(body).map(({ key, words }) => (
    <p key={key} className="break-words leading-relaxed">
      {words.map((word, place) => (
        <Piece key={`${key}-${place.toString()}`} word={word} />
      ))}
    </p>
  ));
}

/** The text of an article never changes order, so a place names a paragraph. */
function paragraphs(body: ArticlePage["body"]) {
  return body.map((words, place) => ({ key: place.toString(), words }));
}

/** A name in a sentence has its logo before it. Teams have no page yet. */
function Piece({ word }: { readonly word: Word }) {
  if ("text" in word) {
    return word.text;
  }
  if ("team" in word) {
    return (
      <span className="font-medium">
        <Logo logo={word.team.logo} />
        {word.team.name}
      </span>
    );
  }
  return (
    <a
      href={tournamentAddress(word.tournament.id)}
      className="-my-3 inline-block min-w-11 py-3 text-link hover:underline"
    >
      <Logo logo={word.tournament.logo} />
      {word.tournament.name}
    </a>
  );
}

function Logo({ logo }: { readonly logo: string | null | undefined }) {
  return (
    <span className="me-1 inline-block align-middle">
      <Crest logo={logo} size="text" />
    </span>
  );
}

function Other({ article }: { readonly article: ArticleCard }) {
  return (
    <a
      href={articleAddress(article.number)}
      className="flex min-h-11 items-center gap-3 font-medium hover:underline"
    >
      <span aria-hidden="true" className="relative h-14 w-24 shrink-0 bg-scene">
        {article.drawing && <Scene drawing={article.drawing} isMirrored={article.is_mirrored} />}
      </span>
      <span className="min-w-0 break-words">{article.headline}</span>
    </a>
  );
}
