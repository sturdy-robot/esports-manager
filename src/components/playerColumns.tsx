// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { ReactLocalization } from "@fluent/react";
import type { RoleSummary } from "../bindings";
import { mobaRole } from "./mobaRole";
import type { Column } from "./ui/DataTable";
import { PlayerLink } from "./ui/PlayerLink";
import type { Pictured } from "./ui/PlayerPicture";
import { PlayerName } from "./ui/PlayerRow";
import { RoleIcon } from "./ui/RoleIcon";

interface Listed extends Pictured {
  readonly nickname: string;
  readonly role: RoleSummary;
}

/** The columns that every table of players starts with. New Game has no page for a player. */
export function playerColumns<Player extends Listed>(
  l10n: ReactLocalization,
  isLink = true,
): readonly [Column<Player>, Column<Player>] {
  return [
    {
      name: l10n.getString("squad-player"),
      cell: (player) => (isLink ? <PlayerLink {...player} /> : <PlayerName {...player} />),
    },
    {
      name: l10n.getString("squad-role"),
      cell: (player) => <RoleIcon {...mobaRole(l10n, player.role)} />,
    },
  ];
}
