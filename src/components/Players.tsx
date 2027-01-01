// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { ReactNode } from "react";
import type { SquadPlayer } from "../bindings";
import { mobaRole } from "./mobaRole";
import { playerColumns } from "./playerColumns";
import { Card } from "./ui/Card";
import { DataTable } from "./ui/DataTable";
import { Morale } from "./ui/Morale";
import { Ovr } from "./ui/Ovr";
import { PlayerCard, PlayerDeck } from "./ui/PlayerCard";
import type { Pictured } from "./ui/PlayerPicture";
import { PlayerRow } from "./ui/PlayerRow";
import type { View } from "./ui/ViewSwitch";

interface PlayersProps {
  readonly title: string;
  readonly players: readonly (SquadPlayer & Pictured)[];
  readonly view: View;
  /** What to show when there is nobody. */
  readonly empty: ReactNode;
}

/** Some of a team's players, as a list or as cards. */
export function Players({ title, players, view, empty }: PlayersProps) {
  const { l10n } = useLocalization();
  if (players.length === 0) {
    return <Card title={title}>{empty}</Card>;
  }
  if (view === "cards") {
    return (
      <section className="flex flex-col gap-3">
        <h2 className="font-semibold text-card">{title}</h2>
        <PlayerDeck label={title}>
          {players.map((player) => (
            <PlayerCard key={player.id} {...player} role={mobaRole(l10n, player.role)} />
          ))}
        </PlayerDeck>
      </section>
    );
  }
  return (
    <Card title={title}>
      <DataTable
        label={title}
        rows={players}
        keyOf={(player) => player.id}
        columns={[
          ...playerColumns(l10n),
          {
            name: l10n.getString("squad-age"),
            isNumber: true,
            shown: "when-wide",
            cell: (player) => player.age,
          },
          {
            name: l10n.getString("player-ovr"),
            isNumber: true,
            cell: (player) => <Ovr value={player.ovr} />,
          },
          {
            name: l10n.getString("player-morale"),
            cell: (player) => <Morale level={player.morale} />,
          },
        ]}
        compact={(player) => (
          <PlayerRow
            {...player}
            role={mobaRole(l10n, player.role)}
            ovr={<Ovr value={player.ovr} />}
            morale={player.morale}
          />
        )}
      />
    </Card>
  );
}
