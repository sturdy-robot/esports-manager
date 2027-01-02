// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactLocalization } from "@fluent/react";
import type { BracketMatchView, BracketSource, MatchRound, RoundName } from "../../bindings";
import { letterOf } from "../../lib/bracket";
import { ordinal } from "../../lib/ordinal";

const nth = (l10n: ReactLocalization, place: number) =>
  l10n.getString("place-ordinal", { place: ordinal(place) });

/** What a message needs to choose the name of a round. */
function roundVars(l10n: ReactLocalization, round: RoundName) {
  return {
    round: round.kind,
    number: "number" in round ? round.number : 0,
    first: round.kind === "places" ? nth(l10n, round.first) : "",
    second: round.kind === "places" ? nth(l10n, round.second) : "",
  };
}

/** What people call a match of a bracket, such as "Upper final". */
export function roundText(l10n: ReactLocalization, round: RoundName): string {
  return l10n.getString("bracket-round", roundVars(l10n, round));
}

/** What people call this match of a bracket. Two semifinals are A and B. */
export function nameText(
  l10n: ReactLocalization,
  matches: readonly BracketMatchView[],
  match: BracketMatchView,
): string {
  return withLetter(l10n, roundText(l10n, match.round), matches, matches.indexOf(match));
}

function withLetter(
  l10n: ReactLocalization,
  text: string,
  matches: readonly BracketMatchView[],
  index: number,
): string {
  const letter = letterOf(matches, index);
  return letter ? l10n.getString("bracket-one-of", { match: text, letter }) : text;
}

/** What people call a match of any stage. */
export function matchRoundText(l10n: ReactLocalization, round: MatchRound): string {
  switch (round.kind) {
    case "match_day":
      return l10n.getString("match-day", { number: round.number });
    case "deciding":
      return l10n.getString("match-deciding");
    case "bracket":
      return l10n.getString("match-round-of", {
        round: roundText(l10n, round.round),
        part: round.stage,
      });
  }
}

/** What decides a place that nobody has yet. */
export function sourceText(
  l10n: ReactLocalization,
  source: BracketSource,
  matches: readonly BracketMatchView[],
): string {
  switch (source.kind) {
    case "place":
      return l10n.getString("bracket-place", {
        place: nth(l10n, source.place),
        stage: source.stage,
      });
    case "seed":
      return l10n.getString("bracket-seed", { number: source.number });
    case "winner":
    case "loser": {
      const round = matches[source.of]?.round;
      if (!round) {
        return "";
      }
      const vars = roundVars(l10n, round);
      const text =
        source.kind === "winner"
          ? l10n.getString("bracket-winner", vars)
          : l10n.getString("bracket-loser", vars);
      return withLetter(l10n, text, matches, source.of);
    }
  }
}

/** Places that are beside each other, such as "5th and 6th". */
export function placesText(l10n: ReactLocalization, first: number, last: number): string {
  if (first === last) {
    return nth(l10n, first);
  }
  const ends = { first: nth(l10n, first), last: nth(l10n, last) };
  return last === first + 1
    ? l10n.getString("bracket-two-places", ends)
    : l10n.getString("bracket-places", ends);
}
