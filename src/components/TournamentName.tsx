// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { TournamentSummary } from "../bindings";
import { tournamentAddress } from "../lib/address";
import { Crest } from "./ui/Crest";

interface TournamentNameProps {
  readonly tournament: TournamentSummary;
  /** One more line, such as what the name stands for. */
  readonly detail?: string | null | undefined;
}

/** A tournament in a table's first cell: its logo, and its name as a link. */
export function TournamentName({ tournament, detail }: TournamentNameProps) {
  return (
    <span className="flex min-w-0 items-center gap-3 py-1">
      <Crest logo={tournament.logo} size="small" />
      <span className="min-w-0 break-words">
        <a
          href={tournamentAddress(tournament.id)}
          className="inline-flex min-h-11 min-w-11 items-center text-link hover:underline"
        >
          {tournament.name}
        </a>
        {detail && <span className="-mt-2 block pb-1 font-normal text-muted">{detail}</span>}
      </span>
    </span>
  );
}
