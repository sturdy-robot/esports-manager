// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ArticleCard } from "../../bindings";
import { Crest } from "../ui/Crest";

const SIZES = {
  /** At the top of the news page. */
  lead: { frame: "min-h-43 md:min-h-80", score: "text-[min(4rem,16cqw)]", logo: "lead" },
  /** In the grid under it. */
  card: { frame: "h-38", score: "text-[min(2.25rem,16cqw)]", logo: "story" },
  /** Over its own article. */
  page: { frame: "h-43 md:h-80", score: "text-[min(3.5rem,16cqw)]", logo: "lead" },
} as const;

interface ArticlePictureProps {
  readonly article: Pick<ArticleCard, "drawing" | "result">;
  readonly size: keyof typeof SIZES;
}

/**
 * The scene of an article, with the logos and the score over it. Screen readers
 * skip it, so the article says who won in its own words too.
 */
export function ArticlePicture({ article: { drawing, result }, size }: ArticlePictureProps) {
  const { frame, score, logo } = SIZES[size];
  return (
    <div
      aria-hidden="true"
      className={`@container relative grid w-full shrink-0 place-items-center overflow-hidden bg-scene ${frame}`}
    >
      {drawing && <Scene drawing={drawing} />}
      {result && (
        <div className="relative flex items-center gap-[min(1.5rem,4cqw)] font-semibold text-on-scene">
          <Crest logo={result.winner.logo} size={logo} />
          <span className={`whitespace-nowrap leading-none ${score}`}>
            {result.won}
            {"\u2013"}
            {result.lost}
          </span>
          <Crest logo={result.loser.logo} size={logo} />
        </div>
      )}
    </div>
  );
}

/** As an image, a mod's drawing can't run scripts or load anything. */
export function Scene({ drawing }: { readonly drawing: string }) {
  return (
    <img
      alt=""
      src={`data:image/svg+xml,${encodeURIComponent(drawing)}`}
      className="absolute inset-0 size-full object-cover"
    />
  );
}
