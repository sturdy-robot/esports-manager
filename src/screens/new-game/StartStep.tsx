// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { ReactNode } from "react";
import type { Start } from "../../bindings";
import { Card } from "../../components/ui/Card";
import { ChoiceCards } from "../../components/ui/ChoiceCards";
import { CoachPicture } from "../../components/ui/CoachPicture";
import { Crest } from "../../components/ui/Crest";
import { Icon } from "../../components/ui/Icon";
import { IconButton } from "../../components/ui/IconButton";
import type { IconName } from "../../components/ui/icons";
import { backgroundWords, worldName } from "../../components/worldWords";
import { gameDay } from "../../lib/dates";
import type { StepProps } from "./CoachStep";
import { findTeam } from "./choices";

type Earlier = "world" | "coach" | "team";

interface StartStepProps extends StepProps {
  readonly onReturn: (step: Earlier) => void;
}

export function StartStep({ offer, draft, onChange, onReturn }: StartStepProps) {
  const { l10n } = useLocalization();
  const option = (value: Start, icon: IconName, title: string, day: string, about: string) => ({
    value,
    picture: <Icon name={icon} size="large" />,
    title,
    children: (
      <>
        <span className="block first-letter:uppercase">
          {l10n.getString("new-when-day", { day: gameDay(day) })}
        </span>
        <span className="block text-muted">{about}</span>
      </>
    ),
  });
  return (
    <div className="grid items-start gap-6 md:grid-cols-2">
      <ChoiceCards
        label={l10n.getString("new-when-question")}
        value={draft.start}
        onChange={(start) => onChange({ start })}
        options={[
          option(
            "season",
            "match",
            l10n.getString("new-when-season"),
            offer.season_start,
            l10n.getString("new-when-season-about"),
          ),
          option(
            "roster",
            "transfers",
            l10n.getString("new-when-roster"),
            offer.roster_start,
            l10n.getString("new-when-roster-about"),
          ),
        ]}
      />
      <Summary offer={offer} draft={draft} onReturn={onReturn} />
    </div>
  );
}

function Summary({ offer, draft, onReturn }: Omit<StartStepProps, "onChange">) {
  const { l10n } = useLocalization();
  const [base] = offer.packages;
  const background = offer.backgrounds.find(({ id }) => id === draft.background);
  const team = findTeam(offer, draft.team)?.team.team;
  return (
    <Card title={l10n.getString("new-summary")}>
      <div>
        {base && (
          <Row
            picture={<Icon name="world" size="large" />}
            name={l10n.getString("new-world")}
            value={worldName(l10n, base)}
            onEdit={() => onReturn("world")}
          />
        )}
        {background && (
          <Row
            picture={<CoachPicture picture={draft.picture} size="list" />}
            name={l10n.getString("new-coach")}
            value={l10n.getString("new-summary-coach", {
              name: draft.name.trim(),
              background: backgroundWords(l10n, background).name,
            })}
            onEdit={() => onReturn("coach")}
          />
        )}
        {team && (
          <Row
            picture={<Crest logo={team.logo} />}
            name={l10n.getString("new-team")}
            value={team.name}
            onEdit={() => onReturn("team")}
          />
        )}
      </div>
    </Card>
  );
}

interface RowProps {
  readonly picture: ReactNode;
  readonly name: string;
  readonly value: string;
  readonly onEdit: () => void;
}

function Row({ picture, name, value, onEdit }: RowProps) {
  const { l10n } = useLocalization();
  return (
    <div className="flex items-center gap-3 border-divider border-b py-2 last:border-b-0">
      <span className="grid w-10 shrink-0 place-items-center">{picture}</span>
      <div className="min-w-0 grow break-words">
        <p className="text-label text-muted">{name}</p>
        <p className="font-semibold">{value}</p>
      </div>
      <IconButton
        icon="edit"
        label={l10n.getString("new-summary-change", { what: name })}
        onPress={onEdit}
      />
    </div>
  );
}
