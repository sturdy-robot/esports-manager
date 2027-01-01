// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import { NameTip } from "./NameTip";
import { StatusTile } from "./StatusTile";

export const RESULTS = ["won", "drawn", "lost"] as const;
type MatchResult = (typeof RESULTS)[number];

const LOOKS: Record<MatchResult, string> = {
  won: "bg-result-won",
  drawn: "bg-result-drawn",
  lost: "bg-result-lost",
};
const LETTER = "text-on-result text-label font-semibold";

function textOf(l10n: ReactLocalization, result: MatchResult) {
  switch (result) {
    case "won":
      return { name: l10n.getString("result-won"), letter: l10n.getString("result-won-letter") };
    case "drawn":
      return {
        name: l10n.getString("result-drawn"),
        letter: l10n.getString("result-drawn-letter"),
      };
    case "lost":
      return { name: l10n.getString("result-lost"), letter: l10n.getString("result-lost-letter") };
  }
}

interface ResultProps {
  readonly result: MatchResult;
  readonly showWord?: boolean;
}

/** How one match ended for a team. The letter says it without the colour. */
export function Result({ result, showWord = false }: ResultProps) {
  const { l10n } = useLocalization();
  const { name, letter } = textOf(l10n, result);
  return (
    <StatusTile word={name} showWord={showWord} look={`${LETTER} ${LOOKS[result]}`}>
      {letter}
    </StatusTile>
  );
}

interface LastFiveProps {
  /** Up to five, from the oldest to the newest. */
  readonly results: readonly MatchResult[];
  /** Outside a table, large text may need two lines. */
  readonly canWrap?: boolean;
}

/** A team's last matches. One stop for the keyboard and for screen readers. */
export function LastFive({ results, canWrap = false }: LastFiveProps) {
  const { l10n } = useLocalization();
  const names = results.map((result) => textOf(l10n, result).name).join(", ");
  const name = l10n.getString("last-matches", { results: names });
  return (
    <NameTip name={name}>
      <span
        role="img"
        aria-label={name}
        // biome-ignore lint/a11y/noNoninteractiveTabindex: the keyboard must reach the name too (SETT-006)
        tabIndex={0}
        className={`inline-flex select-none gap-1 ${canWrap ? "flex-wrap" : ""}`}
      >
        {results.map((result, place) => (
          <span
            // biome-ignore lint/suspicious/noArrayIndexKey: a match has no other identity here, and its place is what it means
            key={place}
            className={`grid size-5 place-items-center ${LETTER} ${LOOKS[result]}`}
          >
            {textOf(l10n, result).letter}
          </span>
        ))}
      </span>
    </NameTip>
  );
}
