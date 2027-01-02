// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { PlayerPage } from "../../bindings";
import { Card } from "../../components/ui/Card";
import { Facts } from "../../components/ui/Facts";
import { MatchTable } from "./MatchTable";

/** Every match in which a player took part. */
export function Matches({ player }: { readonly player: PlayerPage }) {
  const { l10n } = useLocalization();
  const { played, won, games } = player.totals;
  return (
    <>
      {played > 0 && (
        <div className="bg-raised px-5 py-4">
          <Facts
            facts={[
              { name: l10n.getString("place-matches"), value: played },
              { name: l10n.getString("player-matches-won"), value: won },
              {
                name: l10n.getString("player-games"),
                value: l10n.getString("match-score", { first: games[0], second: games[1] }),
              },
            ]}
          />
        </div>
      )}
      <Card title={l10n.getString("player-all-matches")}>
        <MatchTable player={player} matches={player.matches} isFull />
      </Card>
    </>
  );
}
