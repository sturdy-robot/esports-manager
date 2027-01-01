// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useTournament } from "../../hooks/useTournaments";
import { tournamentAddress } from "../../lib/address";
import { Card } from "../ui/Card";
import { ErrorState, LoadingState } from "../ui/States";
import { lastTable } from "./days";
import { Standings } from "./Standings";

/** The table of a league on another page, with a link to its own. */
export function LeagueTable({ id }: { readonly id: string }) {
  const { l10n } = useLocalization();
  const page = useTournament(id, null);
  const title = l10n.getString("standings");
  if (!page.data) {
    return (
      <Card title={title}>
        {page.isPending ? (
          <LoadingState rows={8} />
        ) : (
          <ErrorState
            title={l10n.getString("tournament-failed")}
            help={l10n.getString("tournament-failed-help")}
            onRetry={() => page.refetch()}
          />
        )}
      </Card>
    );
  }
  const stage = lastTable(page.data);
  return (
    stage?.round_robin && (
      <Standings
        name={stage.name}
        groups={stage.round_robin.table}
        page={page.data}
        head={{ title, link: { label: page.data.tournament.name, href: tournamentAddress(id) } }}
      />
    )
  );
}
