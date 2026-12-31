// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import { Card } from "../components/ui/Card";
import { Crest } from "../components/ui/Crest";
import { DataTable } from "../components/ui/DataTable";
import { Facts } from "../components/ui/Facts";
import type { IconName } from "../components/ui/icons";
import { Ovr } from "../components/ui/Ovr";
import { PlayerCard, PlayerDeck } from "../components/ui/PlayerCard";
import { PlayerName, PlayerRow } from "../components/ui/PlayerRow";
import { RoleIcon } from "../components/ui/RoleIcon";
import { EmptyState, ErrorState, LoadingState } from "../components/ui/States";
import { type View, ViewSwitch } from "../components/ui/ViewSwitch";

const TEAM = "Jacaré Esports";

interface Player {
  readonly id: string;
  readonly nickname: string;
  readonly role: { readonly icon: IconName; readonly word: string };
  readonly age: number;
  readonly ovr: number;
}

/** A team's players, in both views. */
export function People() {
  const { l10n } = useLocalization();
  const [view, setView] = useState<View>("list");
  const top = { icon: "top", word: l10n.getString("gallery-top") } as const;
  const support = { icon: "support", word: l10n.getString("gallery-support") } as const;
  const players: readonly Player[] = [
    { id: "player:tijolo", nickname: "Tijolo", role: top, age: 24, ovr: 78 },
    { id: "player:abraco", nickname: "Abraço", role: support, age: 26, ovr: 76 },
  ];
  const title = l10n.getString("gallery-players");
  return (
    <>
      <div className="flex flex-wrap items-center justify-between gap-4">
        <ViewSwitch view={view} onChange={setView} />
        <Facts
          facts={[
            { name: title, value: l10n.getString("gallery-players-value") },
            { name: l10n.getString("gallery-age"), value: "25" },
          ]}
        />
      </div>
      {view === "cards" ? (
        <PlayerDeck label={title}>
          {players.map((player) => (
            <PlayerCard key={player.id} {...player} />
          ))}
        </PlayerDeck>
      ) : (
        <Card title={title}>
          <DataTable
            label={title}
            rows={players}
            keyOf={(player) => player.id}
            columns={[
              {
                name: l10n.getString("gallery-player"),
                cell: (player) => <PlayerName {...player} />,
              },
              {
                name: l10n.getString("gallery-role"),
                cell: (player) => <RoleIcon {...player.role} />,
              },
              {
                name: l10n.getString("gallery-age"),
                isNumber: true,
                shown: "when-wide",
                cell: (player) => player.age,
              },
              {
                name: l10n.getString("player-ovr"),
                isNumber: true,
                cell: (player) => <Ovr value={player.ovr} />,
              },
            ]}
            compact={(player) => <PlayerRow {...player} />}
          />
        </Card>
      )}
      <States />
    </>
  );
}

function States() {
  const { l10n } = useLocalization();
  const [tries, setTries] = useState(0);
  return (
    <div className="grid gap-4 md:grid-cols-3">
      <Card title={l10n.getString("gallery-substitutes")}>
        <EmptyState
          title={l10n.getString("gallery-substitutes-none")}
          help={l10n.getString("gallery-substitutes-help")}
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
        <p className="flex items-center gap-3 font-semibold">
          <Crest />
          {TEAM}
        </p>
      </Card>
    </div>
  );
}
