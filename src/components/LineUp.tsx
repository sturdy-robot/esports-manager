// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { ReactNode } from "react";
import type { RoleSummary } from "../bindings";
import { mobaRole } from "./mobaRole";
import { playerColumns } from "./playerColumns";
import { Card } from "./ui/Card";
import { DataTable } from "./ui/DataTable";
import type { Pictured } from "./ui/PlayerPicture";
import { PlayerRow } from "./ui/PlayerRow";
import { EmptyState } from "./ui/States";

interface Starter extends Pictured {
  readonly nickname: string;
  readonly role: RoleSummary;
}

interface LineUpProps<Player extends Starter> {
  readonly title: string;
  readonly players: readonly Player[];
  /** An `Ovr`, or a range in words. */
  readonly ovr: (player: Player) => ReactNode;
  readonly link?: { readonly label: string; readonly href: string };
}

/** The players who start for a team, in the order of their roles. */
export function LineUp<Player extends Starter>({
  title,
  players,
  ovr,
  ...head
}: LineUpProps<Player>) {
  const { l10n } = useLocalization();
  return (
    <Card title={title} {...head}>
      {players.length === 0 ? (
        <EmptyState
          title={l10n.getString("squad-starters-none")}
          help={l10n.getString("squad-starters-none-help")}
        />
      ) : (
        <DataTable
          isSmall
          label={title}
          rows={players}
          keyOf={(player) => player.id}
          columns={[
            ...playerColumns<Player>(l10n),
            { name: l10n.getString("player-ovr"), isNumber: true, cell: ovr },
          ]}
          compact={(player) => (
            <PlayerRow {...player} role={mobaRole(l10n, player.role)} ovr={ovr(player)} />
          )}
        />
      )}
    </Card>
  );
}
