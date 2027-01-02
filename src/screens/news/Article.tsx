// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { Fragment, type ReactNode } from "react";
import type { ArticleCard, ArticlePage, Word } from "../../bindings";
import { ArticlePicture, Scene } from "../../components/news/ArticlePicture";
import { Byline } from "../../components/news/Byline";
import { BackLink } from "../../components/ui/BackLink";
import { Card } from "../../components/ui/Card";
import { Crest } from "../../components/ui/Crest";
import { PageHeader } from "../../components/ui/PageHeader";
import { PlayerInText } from "../../components/ui/PlayerLink";
import { PlayerPicture } from "../../components/ui/PlayerPicture";
import { Quote } from "../../components/ui/Quote";
import { EmptyState, ErrorState, LoadingState } from "../../components/ui/States";
import { useArticle } from "../../hooks/useNews";
import { useArticlePictures } from "../../hooks/usePictures";
import { articleAddress, NEWS, tournamentAddress } from "../../lib/address";
import { languageOf } from "../../lib/languages";
import { Aside } from "./Aside";

/** One article, with more from the same portal beside it. */
export function Article({ number }: { readonly number: number }) {
  const { l10n } = useLocalization();
  const article = useArticle(number, languageOf(l10n));
  const { card, aside, body = [], more = [] } = article.data ?? {};
  const news = l10n.getString("place-news");
  return (
    <div className="@container flex min-w-0 flex-col gap-4">
      <BackLink label={news} href={NEWS} />
      <div
        className={`grid items-start gap-4 ${more.length > 0 ? "@4xl:grid-cols-[minmax(0,3fr)_minmax(0,1fr)]" : ""}`}
      >
        <div className="flex min-w-0 flex-col gap-4">
          <article className="min-w-0 bg-raised">
            {card && <ArticlePicture article={card} size="page" />}
            <div className="flex max-w-3xl flex-col gap-4 px-4 py-6 md:px-7">
              {/* One title from the start, so it keeps the focus while the article loads. */}
              <PageHeader title={card?.headline ?? news} />
              {card && <Byline article={card} isFull />}
              <Body number={number} body={body} />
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
          {aside && <Aside number={number} aside={aside} />}
        </div>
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

interface BodyProps extends Pick<ArticlePage, "body"> {
  readonly number: number;
}

function Body({ number, body }: BodyProps) {
  const withPictures = useArticlePictures(number);
  return paragraphs(body).map(({ key, words, quote }) => (
    <Fragment key={key}>
      <p className="break-words leading-relaxed">
        {words.map((word, place) => (
          <Piece key={`${key}-${place.toString()}`} word={word} withPictures={withPictures} />
        ))}
      </p>
      {quote && <Quote text={quote.map(plain).join("")} />}
    </Fragment>
  ));
}

/** The text of an article never changes order, so a place names a paragraph. */
function paragraphs(body: ArticlePage["body"]) {
  return body.map((paragraph, place) => ({ key: place.toString(), ...paragraph }));
}

/** People say a name without its picture or link. */
function plain(word: Word) {
  if ("text" in word) {
    return word.text;
  }
  if ("player" in word) {
    return word.player.nickname;
  }
  return "team" in word ? word.team.name : word.tournament.name;
}

interface PieceProps {
  readonly word: Word;
  readonly withPictures: ReturnType<typeof useArticlePictures>;
}

/** A name in a sentence has its picture before it. Teams have no page yet. */
function Piece({ word, withPictures }: PieceProps) {
  if ("text" in word) {
    return word.text;
  }
  if ("team" in word) {
    return (
      <span className="font-medium">
        <InText>
          <Crest logo={word.team.logo} size="text" />
        </InText>
        {word.team.name}
      </span>
    );
  }
  if ("player" in word) {
    return withPictures([word.player]).map(({ id, nickname, picture }) => (
      <PlayerInText key={id} id={id}>
        <InText>
          <PlayerPicture id={id} picture={picture} size="text" />
        </InText>
        {nickname}
      </PlayerInText>
    ));
  }
  return (
    <a
      href={tournamentAddress(word.tournament.id)}
      className="-my-3 inline-block min-w-11 py-3 text-link hover:underline"
    >
      <InText>
        <Crest logo={word.tournament.logo} size="text" />
      </InText>
      {word.tournament.name}
    </a>
  );
}

function InText({ children }: { readonly children: ReactNode }) {
  return <span className="me-1 inline-block align-middle">{children}</span>;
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
