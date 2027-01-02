// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { BracketMatchView, BracketSide, TournamentPage } from "../../bindings";
import { gameDay } from "../../lib/dates";
import { Crest } from "../ui/Crest";
import { MARKED } from "../ui/marked";
import { nameText, sourceText } from "./roundText";

interface BracketMatchProps {
  readonly match: BracketMatchView;
  readonly page: TournamentPage;
  /** Every match of the bracket, because a team can come from any of them. */
  readonly matches: readonly BracketMatchView[];
}

/** What a match is called, and when it is. */
export function MatchName({ match, page, matches }: BracketMatchProps) {
  const { l10n } = useLocalization();
  const { day } = match;
  return (
    <div className="flex flex-wrap items-baseline justify-between gap-x-2">
      <p className="min-w-0 break-words font-semibold text-label">
        {nameText(l10n, matches, match)}
      </p>
      <p className="text-label text-muted">
        {day === page.today
          ? l10n.getString("bracket-today")
          : l10n.getString("bracket-day", { day: gameDay(day) })}
      </p>
    </div>
  );
}

/** Both teams of a match, with their games. */
export function MatchTeams({ match, page, matches }: BracketMatchProps) {
  const { first, second, score } = match;
  const isYours = [first.team, second.team].includes(page.yours);
  const [ours, theirs] = score ?? [undefined, undefined];
  const common = { page, matches };
  return (
    <ul
      className={`divide-y divide-divider border border-divider ${isYours ? MARKED : "bg-raised"}`}
    >
      <Side {...common} side={first} games={ours} other={theirs} />
      <Side {...common} side={second} games={theirs} other={ours} />
    </ul>
  );
}

interface SideProps extends Omit<BracketMatchProps, "match"> {
  readonly side: BracketSide;
  readonly games: number | undefined;
  readonly other: number | undefined;
}

function Side({ side, games = 0, other = 0, page, matches }: SideProps) {
  const { l10n } = useLocalization();
  const team = side.team ? page.teams[side.team] : undefined;
  const look = games > other ? "font-semibold" : games < other ? "text-muted" : "";
  return (
    <li className={`flex min-h-9 items-center gap-2.5 px-2.5 py-0.5 ${look}`}>
      {team ? (
        <Crest logo={team.logo} size="tiny" />
      ) : (
        <span
          aria-hidden="true"
          className="size-5.5 shrink-0 border border-control border-dashed"
        />
      )}
      <span className={`min-w-0 grow break-words ${team ? "" : "text-label text-muted"}`}>
        {team ? team.name : sourceText(l10n, side.from, matches)}
      </span>
      {games !== other && <span>{games}</span>}
    </li>
  );
}
