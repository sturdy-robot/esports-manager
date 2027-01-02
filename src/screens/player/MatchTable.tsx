// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { PlayerMatch, PlayerPage } from "../../bindings";
import { Crest } from "../../components/ui/Crest";
import { DataTable } from "../../components/ui/DataTable";
import { Performance } from "../../components/ui/Performance";
import { Result } from "../../components/ui/Result";
import { EmptyState } from "../../components/ui/States";
import { gameDay } from "../../lib/dates";

interface MatchTableProps {
  readonly player: PlayerPage;
  readonly matches: readonly PlayerMatch[];
  /** What they did in each match, where there is room for it. */
  readonly isFull?: boolean;
}

/** Matches of a player, and how well they played. */
export function MatchTable({ player: { nickname }, matches, isFull = false }: MatchTableProps) {
  const { l10n } = useLocalization();
  if (matches.length === 0) {
    return (
      <EmptyState
        title={l10n.getString("player-matches-none")}
        help={l10n.getString("player-matches-none-help", { player: nickname })}
      />
    );
  }
  const date = ({ day }: PlayerMatch) => l10n.getString("message-day", { day: gameDay(day) });
  return (
    <DataTable
      isSmall={!isFull}
      label={l10n.getString("place-matches")}
      rows={matches}
      // Two teams can meet twice in one day, so only the place names a match.
      keyOf={(match) => String(matches.indexOf(match))}
      columns={[
        { name: l10n.getString("player-match-day"), cell: date },
        {
          name: l10n.getString("player-match-against"),
          cell: (match) => <Against match={match} />,
        },
        { name: l10n.getString("player-match-result"), cell: (match) => <Score match={match} /> },
        ...(isFull
          ? [
              {
                name: l10n.getString("player-match-kda"),
                cell: (match: PlayerMatch) => <Kda match={match} />,
              },
            ]
          : []),
        {
          name: l10n.getString("player-match-mark", { player: nickname }),
          cell: ({ mark }) => <Performance mark={mark} showWord />,
        },
      ]}
      compact={(match) => (
        <div className="flex flex-col gap-1.5">
          <div className="flex flex-wrap items-center justify-between gap-x-4 font-semibold">
            <Against match={match} />
            <span className="font-normal text-muted">{date(match)}</span>
          </div>
          <div className="flex flex-wrap items-center gap-x-4 gap-y-1">
            <Score match={match} />
            <Performance mark={match.mark} showWord />
            {isFull && <Kda match={match} />}
          </div>
        </div>
      )}
    />
  );
}

function Against({ match: { rival } }: { readonly match: PlayerMatch }) {
  return (
    <span className="inline-flex max-w-full items-center gap-2 align-middle">
      <Crest logo={rival.logo} size="text" />
      <span className="min-w-0 break-words">{rival.name}</span>
    </span>
  );
}

function Score({ match: { score } }: { readonly match: PlayerMatch }) {
  const { l10n } = useLocalization();
  const [ours, theirs] = score;
  return (
    <span className="inline-flex items-center gap-2 align-middle">
      <Result result={ours > theirs ? "won" : "lost"} />
      {l10n.getString("match-score", { first: ours, second: theirs })}
    </span>
  );
}

function Kda({ match: { kills, deaths, assists } }: { readonly match: PlayerMatch }) {
  const { l10n } = useLocalization();
  const numbers = { kills, deaths, assists };
  return (
    <>
      <span aria-hidden="true">{l10n.getString("player-kda", numbers)}</span>
      <span className="sr-only">{l10n.getString("player-kda-spoken", numbers)}</span>
    </>
  );
}
