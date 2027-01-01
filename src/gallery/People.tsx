// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import type { SquadPlayer } from "../bindings";
import { Players } from "../components/Players";
import { Card } from "../components/ui/Card";
import { Crest } from "../components/ui/Crest";
import { Facts } from "../components/ui/Facts";
import type { Pictured } from "../components/ui/PlayerPicture";
import { EmptyState, ErrorState, LoadingState } from "../components/ui/States";
import { type View, ViewSwitch } from "../components/ui/ViewSwitch";
import { PICTURE } from "../test/picture";
import { TEAM } from "../test/team";

const PLAYERS: readonly (SquadPlayer & Pictured)[] = [
  {
    id: "player:tijolo",
    picture: null,
    nickname: "Tijolo",
    role: { id: "role:top", name: "Top" },
    age: 24,
    ovr: 78,
    morale: "okay",
  },
  {
    id: "player:abraco",
    picture: PICTURE,
    nickname: "Abraço",
    role: { id: "role:support", name: "Support" },
    age: 26,
    ovr: 76,
    morale: "high",
  },
];

/** A team's players, in both views. */
export function People() {
  const { l10n } = useLocalization();
  const [view, setView] = useState<View>("list");
  const title = l10n.getString("squad-players");
  return (
    <>
      <div className="flex flex-wrap items-center justify-between gap-4">
        <ViewSwitch view={view} onChange={setView} />
        <Facts
          facts={[
            { name: title, value: l10n.getString("gallery-players-value") },
            { name: l10n.getString("squad-age"), value: "25" },
          ]}
        />
      </div>
      <Players title={title} players={PLAYERS} view={view} empty={null} />
      <States />
    </>
  );
}

function States() {
  const { l10n } = useLocalization();
  const [tries, setTries] = useState(0);
  return (
    <div className="grid gap-4 md:grid-cols-3">
      <Card title={l10n.getString("squad-substitutes")}>
        <EmptyState
          title={l10n.getString("squad-substitutes-none")}
          help={l10n.getString("squad-substitutes-none-help")}
        />
      </Card>
      <Card title={l10n.getString("gallery-inbox")}>
        <LoadingState rows={2} />
      </Card>
      <Card title={l10n.getString("gallery-save")}>
        <ErrorState
          title={l10n.getString("gallery-save-failed")}
          help={l10n.getString("gallery-save-tries", { tries })}
          onRetry={() => setTries(tries + 1)}
        />
      </Card>
      <Card title={l10n.getString("gallery-team")}>
        <p className="flex flex-wrap items-center gap-3 font-semibold">
          <Crest logo={TEAM.logo} />
          <Crest logo={null} />
          {TEAM.name}
        </p>
      </Card>
    </div>
  );
}
