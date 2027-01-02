// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import type {
  BracketFact,
  BracketMatchView,
  BracketView,
  StageView,
  TournamentPage,
} from "../../bindings";
import { useWidthInRem } from "../../hooks/useWidthInRem";
import { draw } from "../../lib/bracket";
import { Card } from "../ui/Card";
import { Icon } from "../ui/Icon";
import type { IconName } from "../ui/icons";
import { BracketDrawing } from "./BracketDrawing";
import { BracketList, BracketParts } from "./BracketList";
import { MatchName, MatchTeams } from "./BracketMatch";
import { placesText } from "./roundText";

interface BracketProps {
  readonly stage: StageView;
  readonly bracket: BracketView;
  readonly page: TournamentPage;
}

/** A bracket, and how it works. Its lines need room, and a play-in has none. */
export function Bracket({ stage, bracket: { matches, facts }, page }: BracketProps) {
  const { element, rem, width } = useWidthInRem();
  const isPlayIn = matches.some(({ part }) => part === "single");
  const drawing = isPlayIn ? undefined : draw(matches, width);
  return (
    <div ref={element} className="flex min-w-0 flex-col gap-6">
      <span ref={rem} aria-hidden="true" className="absolute w-4" />
      {isPlayIn && <PlayIn name={stage.name} matches={matches} page={page} />}
      {drawing && (
        <>
          <BracketDrawing drawing={drawing} matches={matches} page={page} />
          <div className="sr-only">
            <BracketList matches={matches} page={page} />
          </div>
        </>
      )}
      {!isPlayIn && !drawing && <BracketParts matches={matches} page={page} />}
      {facts.length > 0 && <Facts facts={facts} />}
    </div>
  );
}

interface PlayInProps {
  readonly name: string;
  readonly matches: readonly BracketMatchView[];
  readonly page: TournamentPage;
}

function PlayIn({ name, matches, page }: PlayInProps) {
  const { l10n } = useLocalization();
  return (
    <ul
      aria-label={name}
      className="grid grid-cols-[repeat(auto-fit,minmax(min(100%,17rem),1fr))] gap-4 bg-raised px-5 py-4"
    >
      {[...matches.entries()].map(([index, match]) => (
        <li key={index} className="flex min-w-0 flex-col gap-0.5">
          <MatchName match={match} page={page} matches={matches} />
          <MatchTeams match={match} page={page} matches={matches} />
          <p className="mt-1 text-muted">{stakeText(l10n, match)}</p>
        </li>
      ))}
    </ul>
  );
}

/** What a match of a play-in is for. */
function stakeText(l10n: ReactLocalization, { winner, loser }: BracketMatchView): string {
  if (winner.kind === "goes_on") {
    return l10n.getString("bracket-winner-goes-on", { stage: winner.stage });
  }
  return loser.kind === "out" ? l10n.getString("bracket-loser-is-out") : "";
}

function Facts({ facts }: { readonly facts: readonly BracketFact[] }) {
  const { l10n } = useLocalization();
  return (
    <Card title={l10n.getString("bracket-how")}>
      <ul className="grid grid-cols-[repeat(auto-fit,minmax(min(100%,17rem),1fr))] gap-4">
        {facts.map((fact) => {
          const { icon, title, help } = textOf(l10n, fact);
          return (
            <li key={title} className="flex items-start gap-3">
              <span className="text-muted">
                <Icon name={icon} />
              </span>
              <div className="min-w-0 break-words">
                <p className="font-semibold">{title}</p>
                <p className="text-muted">{help}</p>
              </div>
            </li>
          );
        })}
      </ul>
    </Card>
  );
}

interface FactText {
  readonly icon: IconName;
  readonly title: string;
  readonly help: string;
}

function textOf(l10n: ReactLocalization, fact: BracketFact): FactText {
  switch (fact.kind) {
    case "gives_places": {
      const { count, stage } = fact;
      return {
        icon: "match",
        title: l10n.getString("bracket-gives-places", { count, stage }),
        help: l10n.getString("bracket-gives-places-help"),
      };
    }
    case "second_chance":
      return {
        icon: "retry",
        title: l10n.getString("bracket-second-chance", {
          places: placesText(l10n, fact.first, fact.last),
        }),
        help: l10n.getString("bracket-second-chance-help"),
      };
    case "must_win":
      return {
        icon: "quit",
        title: l10n.getString("bracket-must-win", {
          places: placesText(l10n, fact.first, fact.last),
          times: fact.times,
        }),
        help: l10n.getString("bracket-must-win-help"),
      };
    case "two_losses":
      return {
        icon: "retry",
        title: l10n.getString("bracket-two-losses"),
        help: l10n.getString("bracket-two-losses-help"),
      };
    case "one_loss":
      return {
        icon: "quit",
        title: l10n.getString("bracket-one-loss"),
        help: l10n.getString("bracket-one-loss-help"),
      };
    case "skips":
      return {
        icon: "skip",
        title: l10n.getString("standings-skip", { count: fact.count }),
        help: l10n.getString("bracket-skips-help", { stage: fact.stage }),
      };
  }
}
