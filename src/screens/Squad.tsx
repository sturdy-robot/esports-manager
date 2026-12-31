// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import type { Squad as SquadData } from "../bindings";
import { Players } from "../components/Players";
import { Button } from "../components/ui/Button";
import { Crest } from "../components/ui/Crest";
import { Facts } from "../components/ui/Facts";
import { PageHeader } from "../components/ui/PageHeader";
import { EmptyState, ErrorState, LoadingState } from "../components/ui/States";
import { type View, ViewSwitch } from "../components/ui/ViewSwitch";
import { useSquad } from "../hooks/useSquad";

/** The user's own team. */
export function Squad({ onBack }: { readonly onBack: () => void }) {
  const { l10n } = useLocalization();
  const squad = useSquad();
  return (
    <main className="mx-auto flex max-w-7xl flex-col gap-4 p-6">
      <PageHeader title={l10n.getString("squad-title")}>
        <Button label={l10n.getString("squad-back")} icon="back" onPress={onBack} />
      </PageHeader>
      {squad.data ? (
        <Team squad={squad.data} />
      ) : squad.isPending ? (
        <LoadingState rows={5} />
      ) : (
        <ErrorState
          title={l10n.getString("squad-failed")}
          help={l10n.getString("squad-failed-help")}
          onRetry={() => squad.refetch()}
        />
      )}
    </main>
  );
}

function Team({ squad }: { readonly squad: SquadData }) {
  const { l10n } = useLocalization();
  const [view, setView] = useState<View>("list");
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
  return (
    <>
      <div className="flex flex-wrap items-center justify-between gap-4">
        <p className="flex min-w-0 items-center gap-3 font-semibold text-card">
          <Crest />
          <span className="min-w-0 break-words">{squad.team.name}</span>
        </p>
        <Facts facts={facts} />
      </div>
      <div>
        <ViewSwitch view={view} onChange={setView} />
      </div>
      <Players
        title={l10n.getString("squad-starters")}
        players={squad.starters}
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
        players={squad.substitutes}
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
