// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ArticleCard, ArticleRivals } from "../../bindings";
import { useArticlePictures } from "../../hooks/usePictures";
import { Crest } from "../ui/Crest";
import { PlayerPicture } from "../ui/PlayerPicture";

const SIZES = {
  /** At the top of the news page. */
  lead: { frame: "min-h-43 md:min-h-80", score: "text-[min(4rem,16cqw)]", logo: "lead" },
  /** In the grid under it. */
  card: { frame: "h-38", score: "text-[min(2.25rem,16cqw)]", logo: "story" },
  /** Over its own article. */
  page: { frame: "h-43 md:h-80", score: "text-[min(3.5rem,16cqw)]", logo: "lead" },
} as const;

interface ArticlePictureProps {
  readonly article: Pick<ArticleCard, "number" | "drawing" | "is_mirrored" | "result" | "rivals">;
  readonly size: keyof typeof SIZES;
}

/**
 * The scene of an article, with the logos and the score over it, or the pictures of
 * two rivals. Screen readers skip it, so the article says the same in its own words.
 */
export function ArticlePicture({ article, size }: ArticlePictureProps) {
  const { drawing, result, rivals } = article;
  const { frame, score, logo } = SIZES[size];
  return (
    <div
      aria-hidden="true"
      className={`@container relative grid w-full shrink-0 place-items-center overflow-hidden bg-scene ${frame}`}
    >
      {drawing && <Scene drawing={drawing} isMirrored={article.is_mirrored} />}
      {result && (
        <div className="relative flex items-center gap-[min(1.5rem,4cqw)] font-semibold text-on-scene">
          <Crest logo={result.first.team.logo} size={logo} />
          <span className={`whitespace-nowrap leading-none ${score}`}>
            {result.first.won}
            {"\u2013"}
            {result.second.won}
          </span>
          <Crest logo={result.second.team.logo} size={logo} />
        </div>
      )}
      {rivals && <Rivals number={article.number} rivals={rivals} size={logo} />}
    </div>
  );
}

interface RivalsProps {
  readonly number: number;
  readonly rivals: ArticleRivals;
  readonly size: "lead" | "story";
}

/** On the side that each one's team has in their match. */
function Rivals({ number, rivals: { first, second }, size }: RivalsProps) {
  const withPictures = useArticlePictures(number);
  return (
    <div className="relative flex items-center gap-[min(2rem,8cqw)]">
      {withPictures([first.player, second.player]).map(({ id, picture }) => (
        <PlayerPicture key={id} id={id} picture={picture} size={size} />
      ))}
    </div>
  );
}

/** As an image, a mod's drawing can't run scripts or load anything. */
export function Scene({
  drawing,
  isMirrored,
}: {
  readonly drawing: string;
  readonly isMirrored: boolean;
}) {
  return (
    <img
      alt=""
      src={`data:image/svg+xml,${encodeURIComponent(drawing)}`}
      className={`absolute inset-0 size-full object-cover ${isMirrored ? "-scale-x-100" : ""}`}
    />
  );
}
