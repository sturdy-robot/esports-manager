// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { Offer } from "../../bindings";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import { ChoiceCards } from "../../components/ui/ChoiceCards";
import { DetailList } from "../../components/ui/DetailList";
import { Icon } from "../../components/ui/Icon";
import { regionName, worldName } from "../../components/worldWords";
import { gameDay } from "../../lib/dates";

/** The game has one world until people can install others. */
export function WorldStep({ offer }: { readonly offer: Offer }) {
  const { l10n } = useLocalization();
  const [base] = offer.packages;
  if (!base) {
    return null;
  }
  const name = worldName(l10n, base);
  const teams = offer.regions.reduce((sum, region) => sum + region.teams.length, 0);
  const soon = { status: "unavailable", reason: l10n.getString("menu-soon") } as const;
  return (
    <div className="grid items-start gap-6 md:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)]">
      <div className="flex min-w-0 flex-col gap-4">
        <ChoiceCards
          label={l10n.getString("new-world")}
          value={base.id}
          onChange={() => undefined}
          options={[
            {
              value: base.id,
              picture: <Icon name="world" size="large" />,
              title: name,
              children: (
                <>
                  <span className="block text-link">{l10n.getString("new-world-ours")}</span>
                  <span className="block text-muted">
                    {l10n.getString("new-world-season", { day: gameDay(offer.season_start) })}
                  </span>
                  <span className="block">
                    {l10n.getString("new-world-size", { leagues: offer.regions.length, teams })}
                  </span>
                </>
              ),
            },
          ]}
        />
        <Button icon="install" label={l10n.getString("new-world-install")} state={soon} />
      </div>
      <div className="hidden md:block">
        <Card title={name}>
          <DetailList
            details={[
              ...offer.regions.map((region) => ({
                name: regionName(l10n, region),
                value: l10n.getString("new-world-teams", { teams: region.teams.length }),
              })),
              { name: l10n.getString("new-world-licence"), value: base.licence },
            ]}
          />
          <Button icon="edit" label={l10n.getString("new-world-edit")} state={soon} />
        </Card>
      </div>
    </div>
  );
}
