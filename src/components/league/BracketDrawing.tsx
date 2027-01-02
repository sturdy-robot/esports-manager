// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { BracketMatchView, TournamentPage } from "../../bindings";
import type { Drawing } from "../../lib/bracket";
import { MatchName, MatchTeams } from "./BracketMatch";

interface BracketDrawingProps {
  readonly drawing: Drawing;
  readonly matches: readonly BracketMatchView[];
  readonly page: TournamentPage;
}

const rem = (size: number) => `${size}rem`;

/** A bracket with its lines. A screen reader gets the list in place of it. */
export function BracketDrawing({ drawing, matches, page }: BracketDrawingProps) {
  const { l10n } = useLocalization();
  const { width, height, column, spots, parts, lines } = drawing;
  return (
    <div
      aria-hidden="true"
      className="relative"
      style={{ inlineSize: rem(width), blockSize: rem(height) }}
    >
      <svg
        viewBox={`0 0 ${width} ${height}`}
        aria-hidden="true"
        className="absolute inset-0 size-full fill-none stroke-control"
      >
        {lines.map((line) => (
          <path key={line} d={line} strokeWidth={0.0625} />
        ))}
      </svg>
      {parts.map(({ part, top }) => (
        <p
          key={part}
          className="absolute start-0 font-semibold text-card"
          style={{ insetBlockStart: rem(top) }}
        >
          {l10n.getString("bracket-part", { part })}
        </p>
      ))}
      {spots.map(({ match, start, top }) => (
        <div
          key={`${start} ${top}`}
          className="absolute"
          style={{
            inlineSize: rem(column),
            insetInlineStart: rem(start),
            insetBlockStart: rem(top),
          }}
        >
          <div className="absolute inset-x-0 bottom-full pb-0.5">
            <MatchName match={match} page={page} matches={matches} />
          </div>
          <MatchTeams match={match} page={page} matches={matches} />
        </div>
      ))}
    </div>
  );
}
