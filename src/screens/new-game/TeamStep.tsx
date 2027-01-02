// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { HiddenOvr, TeamOffer } from "../../bindings";
import { mobaRole } from "../../components/mobaRole";
import { playerColumns } from "../../components/playerColumns";
import { ChoiceCards } from "../../components/ui/ChoiceCards";
import { Crest } from "../../components/ui/Crest";
import { DataTable } from "../../components/ui/DataTable";
import { Icon } from "../../components/ui/Icon";
import { PlayerRow } from "../../components/ui/PlayerRow";
import { SegmentedChoice } from "../../components/ui/SegmentedChoice";
import { EmptyState } from "../../components/ui/States";
import { regionName } from "../../components/worldWords";
import { useOfferedPictures } from "../../hooks/usePictures";
import type { StepProps } from "./CoachStep";
import { findTeam } from "./choices";

const NO_TEAM = "none";

export function TeamStep({ offer, draft, onChange }: StepProps) {
  const { l10n } = useLocalization();
  const chosen = findTeam(offer, draft.team);
  if (!chosen) {
    return (
      <EmptyState
        title={l10n.getString("new-team-none")}
        help={l10n.getString("new-team-none-help")}
      />
    );
  }
  const { region, team } = chosen;
  const effects = offer.backgrounds.find(({ id }) => id === draft.background)?.effects ?? [];
  const isClose = effects.some(({ effect }) => effect === "close_rival_ranges");
  const ovrText = ({ usual, close }: HiddenOvr) => {
    const { least, most } = isClose ? close : usual;
    return l10n.getString("ovr-range", { least, most });
  };
  return (
    <>
      {offer.regions.length > 1 && (
        <div>
          <SegmentedChoice
            words={{ "aria-label": l10n.getString("new-team-region") }}
            value={region.id}
            options={offer.regions.map((one) => ({ value: one.id, label: regionName(l10n, one) }))}
            onChange={(id) => {
              const first = offer.regions.find((one) => one.id === id)?.teams[0];
              onChange({ team: first?.team.id ?? draft.team });
            }}
          />
        </div>
      )}
      <div className="grid items-start gap-6 md:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)]">
        <ChoiceCards
          label={l10n.getString("new-team")}
          value={draft.team}
          onChange={(id) => onChange({ team: id })}
          options={[
            ...region.teams.map((one) => ({
              value: one.team.id,
              picture: <Crest logo={one.team.logo} size="small" />,
              title: one.team.name,
              fact: one.ovr
                ? { name: l10n.getString("player-ovr"), value: ovrText(one.ovr) }
                : undefined,
            })),
            {
              value: NO_TEAM,
              picture: (
                <span className="grid size-8 shrink-0 place-items-center border border-control">
                  <Icon name="job" />
                </span>
              ),
              title: l10n.getString("new-team-unemployed"),
              children: <span className="block">{l10n.getString("menu-soon")}</span>,
              isUnavailable: true,
            },
          ]}
        />
        <div className="hidden md:block">
          <TeamPanel offer={team} region={regionName(l10n, region)} ovrText={ovrText} />
        </div>
      </div>
    </>
  );
}

interface TeamPanelProps {
  readonly offer: TeamOffer;
  readonly region: string;
  readonly ovrText: (ovr: HiddenOvr) => string;
}

function TeamPanel({ offer: { team, starters }, region, ovrText }: TeamPanelProps) {
  const { l10n } = useLocalization();
  const title = l10n.getString("new-team-starters");
  const withPictures = useOfferedPictures(team.id);
  return (
    <section
      aria-labelledby="new-team-name"
      className="flex min-w-0 flex-col gap-4 bg-raised px-5 py-4"
    >
      <div className="flex flex-wrap items-center gap-4">
        <Crest logo={team.logo} size="large" />
        <div className="min-w-0 grow basis-32">
          <h2 id="new-team-name" className="break-words font-semibold text-name">
            {team.name}
          </h2>
          <p className="text-muted">{region}</p>
        </div>
      </div>
      <div>
        <h3 className="font-semibold text-card">{title}</h3>
        <DataTable
          isSmall
          label={title}
          rows={withPictures(starters)}
          keyOf={(player) => player.id}
          columns={[
            ...playerColumns(l10n, false),
            {
              name: l10n.getString("player-ovr"),
              isNumber: true,
              cell: (player) => ovrText(player.ovr),
            },
          ]}
          compact={(player) => (
            <PlayerRow
              {...player}
              role={mobaRole(l10n, player.role)}
              ovr={ovrText(player.ovr)}
              isLink={false}
            />
          )}
        />
      </div>
      <p className="text-muted">{l10n.getString("new-team-ranges")}</p>
    </section>
  );
}
