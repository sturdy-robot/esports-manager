// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import type { TournamentPage } from "../../bindings";
import { BackLink } from "../../components/ui/BackLink";
import { Crest } from "../../components/ui/Crest";
import { PageHeader } from "../../components/ui/PageHeader";
import { SegmentedChoice } from "../../components/ui/SegmentedChoice";
import { ErrorState, LoadingState } from "../../components/ui/States";
import { Tabs } from "../../components/ui/Tabs";
import { useTournament } from "../../hooks/useTournaments";
import { TOURNAMENTS } from "../../lib/address";
import { Stage } from "./Stage";

/** One league or event, with its table and its matches. */
export function Tournament({ id }: { readonly id: string }) {
  const { l10n } = useLocalization();
  const [split, setSplit] = useState<string | null>(null);
  const page = useTournament(id, split);
  return (
    <>
      <BackLink label={l10n.getString("place-tournaments")} href={TOURNAMENTS} />
      {/* One title from the start, so it keeps the focus while the page loads. */}
      <PageHeader
        title={page.data?.tournament.name ?? l10n.getString("tournament-title")}
        picture={page.data && <Crest logo={page.data.tournament.logo} size="title" />}
        detail={page.data && <Detail page={page.data} />}
      >
        {page.data && page.data.splits.length > 1 && (
          <SegmentedChoice
            words={{ "aria-label": l10n.getString("tournament-splits") }}
            value={page.data.split}
            onChange={setSplit}
            options={page.data.splits.map(({ key, name }) => ({ value: key, label: name }))}
          />
        )}
      </PageHeader>
      {page.data && <Stages key={page.data.split} page={page.data} />}
      {page.isPending && <LoadingState rows={8} />}
      {!page.data && !page.isPending && (
        <ErrorState
          title={l10n.getString("tournament-failed")}
          help={l10n.getString("tournament-failed-help")}
          onRetry={() => page.refetch()}
        />
      )}
    </>
  );
}

function Detail({ page }: { readonly page: TournamentPage }) {
  const { l10n } = useLocalization();
  const teams = Object.keys(page.teams).length;
  const { region } = page;
  return (
    <>
      {page.tournament.full_name && <p>{page.tournament.full_name}</p>}
      <p>
        {region
          ? l10n.getString("tournament-region-teams", { region, teams })
          : l10n.getString("tournament-teams", { teams })}
      </p>
    </>
  );
}

function Stages({ page }: { readonly page: TournamentPage }) {
  const { l10n } = useLocalization();
  const [chosen, setChosen] = useState(page.stage);
  const stage = page.stages.find(({ key }) => key === chosen);
  return (
    <Tabs
      label={l10n.getString("tournament-stages")}
      tabs={page.stages.map(({ key, name }) => ({ value: key, label: name }))}
      value={chosen}
      onChange={setChosen}
    >
      {stage && <Stage page={page} stage={stage} />}
    </Tabs>
  );
}
