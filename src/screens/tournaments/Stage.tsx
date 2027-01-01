// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import { useState } from "react";
import type { RoundRobinView, StageView, TournamentPage } from "../../bindings";
import { daysToShow } from "../../components/league/days";
import { MatchDay } from "../../components/league/MatchDay";
import { Standings } from "../../components/league/Standings";
import { Card } from "../../components/ui/Card";
import { EmptyState } from "../../components/ui/States";
import { dayRange } from "../../lib/dates";
import { SwapButton } from "./SwapButton";

interface StageProps {
  readonly page: TournamentPage;
  readonly stage: StageView;
}

/** One stage: its table and its next matches, or all its match days. */
export function Stage({ page, stage }: StageProps) {
  const { l10n } = useLocalization();
  const { round_robin } = stage;
  if (!round_robin || round_robin.days.length === 0) {
    return (
      <Card title={stage.name}>
        <EmptyState
          title={l10n.getString("stage-dates", dayRange(stage))}
          help={waitText(l10n, stage)}
        />
      </Card>
    );
  }
  return <RoundRobin key={stage.key} page={page} stage={stage} roundRobin={round_robin} />;
}

/** Why a stage shows no matches yet. */
function waitText(l10n: ReactLocalization, stage: StageView): string {
  if (!stage.every_team) {
    return l10n.getString("stage-waits-for-teams");
  }
  return stage.round_robin
    ? l10n.getString("stage-waits-for-split")
    : l10n.getString("stage-every-team");
}

interface RoundRobinProps extends StageProps {
  readonly roundRobin: RoundRobinView;
}

function RoundRobin({ page, stage, roundRobin }: RoundRobinProps) {
  const { l10n } = useLocalization();
  const [view, setView] = useState<"table" | "days">();
  const { days, best_of } = roundRobin;
  // The button that was pressed is gone after the swap, so the other takes the focus.
  const hasSwapped = view !== undefined;
  if (view === "days") {
    return (
      <>
        <SwapButton
          label={l10n.getString("stage-table")}
          icon="back"
          takesFocus={hasSwapped}
          onPress={() => setView("table")}
        />
        <div className="grid grid-cols-[repeat(auto-fit,minmax(min(100%,21rem),1fr))] gap-4">
          {days.map((day) => (
            <MatchDay key={day.number} day={day} page={page} />
          ))}
        </div>
      </>
    );
  }
  const { next, last } = daysToShow(days);
  return (
    <div className="grid min-w-0 items-start gap-4 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
      <Standings name={stage.name} groups={roundRobin.table} page={page} />
      <div className="flex min-w-0 flex-col gap-4">
        {next && <MatchDay day={next} page={page} bestOf={best_of} />}
        {last && <MatchDay day={last} page={page} />}
        <SwapButton
          label={l10n.getString("stage-all-days")}
          icon="list"
          takesFocus={hasSwapped}
          onPress={() => setView("days")}
        />
      </div>
    </div>
  );
}
