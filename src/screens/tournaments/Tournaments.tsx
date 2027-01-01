// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import type { TournamentLine } from "../../bindings";
import { TournamentName } from "../../components/TournamentName";
import { Card } from "../../components/ui/Card";
import { Crest } from "../../components/ui/Crest";
import { type Column, DataTable } from "../../components/ui/DataTable";
import { Icon } from "../../components/ui/Icon";
import { PageHeader } from "../../components/ui/PageHeader";
import { EmptyState, ErrorState, LoadingState } from "../../components/ui/States";
import { useTournaments } from "../../hooks/useTournaments";
import { tournamentAddress } from "../../lib/address";
import { dayRange } from "../../lib/dates";
import { momentText } from "./moment";

/** Every league and event of the year. */
export function Tournaments() {
  const { l10n } = useLocalization();
  const tournaments = useTournaments();
  return (
    <>
      <PageHeader title={l10n.getString("place-tournaments")} />
      {tournaments.data && <Lists lines={tournaments.data} />}
      {tournaments.isPending && <LoadingState rows={5} />}
      {!tournaments.data && !tournaments.isPending && (
        <ErrorState
          title={l10n.getString("tournaments-failed")}
          help={l10n.getString("tournaments-failed-help")}
          onRetry={() => tournaments.refetch()}
        />
      )}
    </>
  );
}

function Lists({ lines }: { readonly lines: readonly TournamentLine[] }) {
  const { l10n } = useLocalization();
  const leagues = lines.filter((line) => typeof line.region === "string");
  const events = lines.filter((line) => typeof line.region !== "string");
  if (lines.length === 0) {
    return (
      <EmptyState
        title={l10n.getString("tournaments-none")}
        help={l10n.getString("tournaments-none-help")}
      />
    );
  }
  return (
    <>
      {leagues.length > 0 && (
        <List
          title={l10n.getString("tournaments-leagues")}
          first={l10n.getString("tournaments-league")}
          lines={leagues}
          others={[
            { name: l10n.getString("tournaments-region"), cell: (line) => line.region },
            ...commonColumns(l10n),
          ]}
        />
      )}
      {events.length > 0 && (
        <List
          title={l10n.getString("tournaments-international")}
          first={l10n.getString("tournaments-event")}
          lines={events}
          others={commonColumns(l10n)}
        />
      )}
    </>
  );
}

function commonColumns(l10n: ReactLocalization): readonly Column<TournamentLine>[] {
  return [
    { name: l10n.getString("tournaments-teams"), isNumber: true, cell: (line) => line.teams },
    { name: l10n.getString("tournaments-now"), cell: (line) => momentText(l10n, line.now) },
    {
      name: l10n.getString("tournaments-this-split"),
      shown: "when-wide",
      cell: (line) => l10n.getString("tournament-dates", dayRange(line.split)),
    },
  ];
}

interface ListProps {
  readonly title: string;
  /** The name of the first column. */
  readonly first: string;
  readonly lines: readonly TournamentLine[];
  readonly others: readonly Column<TournamentLine>[];
}

function List({ title, first, lines, others }: ListProps) {
  const { l10n } = useLocalization();
  const detail = (line: TournamentLine) =>
    line.is_yours ? l10n.getString("tournaments-yours") : line.tournament.full_name;
  return (
    <Card title={title}>
      <DataTable
        label={title}
        rows={lines}
        keyOf={(line) => line.tournament.id}
        isMarked={(line) => line.is_yours}
        columns={[
          {
            name: first,
            cell: (line) => <TournamentName tournament={line.tournament} detail={detail(line)} />,
          },
          ...others,
        ]}
        compact={(line) => <CompactLine line={line} />}
      />
    </Card>
  );
}

/** The whole row opens the page, because it has no other links. */
function CompactLine({ line }: { readonly line: TournamentLine }) {
  const { l10n } = useLocalization();
  const { tournament, region, teams } = line;
  return (
    <a
      href={tournamentAddress(tournament.id)}
      className="-my-3 flex items-center gap-3 px-2.5 py-2 hover:bg-active"
    >
      <Crest logo={tournament.logo} />
      <span className="min-w-0 grow break-words">
        <span className="block font-semibold">{tournament.name}</span>
        <span className="block text-muted">
          {region
            ? l10n.getString("tournament-region-teams", { region, teams })
            : l10n.getString("tournament-teams", { teams })}
        </span>
        <span className="block text-muted">{momentText(l10n, line.now)}</span>
      </span>
      <span className="text-muted">
        <Icon name="right" />
      </span>
    </a>
  );
}
