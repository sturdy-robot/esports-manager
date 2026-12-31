// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import type { Squad as SquadData } from "../bindings";
import { Players } from "../components/Players";
import { Facts } from "../components/ui/Facts";
import { PageHeader } from "../components/ui/PageHeader";
import { EmptyState, ErrorState, LoadingState } from "../components/ui/States";
import { type View, ViewSwitch } from "../components/ui/ViewSwitch";
import { useSquadPictures } from "../hooks/usePictures";
import { useSquad } from "../hooks/useSquad";

/** The user's own team. */
export function Squad() {
  const { l10n } = useLocalization();
  const squad = useSquad();
  const [view, setView] = useState<View>("list");
  return (
    <>
      {/* One title from the start, so it keeps the focus while the squad loads. */}
      <PageHeader
        title={l10n.getString("place-squad")}
        beside={squad.data && <ViewSwitch view={view} onChange={setView} />}
      >
        {squad.data && <SquadFacts squad={squad.data} />}
      </PageHeader>
      {squad.data && <Lineup squad={squad.data} view={view} />}
      {squad.isPending && <LoadingState rows={5} />}
      {!squad.data && !squad.isPending && (
        <ErrorState
          title={l10n.getString("squad-failed")}
          help={l10n.getString("squad-failed-help")}
          onRetry={() => squad.refetch()}
        />
      )}
    </>
  );
}

function SquadFacts({ squad }: { readonly squad: SquadData }) {
  const { l10n } = useLocalization();
  const count = squad.starters.length + squad.substitutes.length;
  const facts = [
    { name: l10n.getString("squad-players"), value: l10n.getString("squad-count", { count }) },
  ];
  if (typeof squad.average_age === "number") {
    facts.push({
      name: l10n.getString("squad-average-age"),
      value: l10n.getString("squad-average-age-value", { age: squad.average_age }),
    });
  }
  return <Facts facts={facts} />;
}

interface LineupProps {
  readonly squad: SquadData;
  readonly view: View;
}

function Lineup({ squad, view }: LineupProps) {
  const { l10n } = useLocalization();
  const withPictures = useSquadPictures();
  return (
    <>
      <Players
        title={l10n.getString("squad-starters")}
        players={withPictures(squad.starters)}
        view={view}
        empty={
          <EmptyState
            title={l10n.getString("squad-starters-none")}
            help={l10n.getString("squad-starters-none-help")}
          />
        }
      />
      <Players
        title={l10n.getString("squad-substitutes")}
        players={withPictures(squad.substitutes)}
        view={view}
        empty={
          <EmptyState
            title={l10n.getString("squad-substitutes-none")}
            help={l10n.getString("squad-substitutes-none-help")}
          />
        }
      />
    </>
  );
}
