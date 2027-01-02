// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { PlayerPage, SkillLine } from "../../bindings";
import { Known } from "../../components/inbox/Known";
import { Card } from "../../components/ui/Card";
import { Facts } from "../../components/ui/Facts";
import { Form } from "../../components/ui/Form";
import { Morale } from "../../components/ui/Morale";
import { Rating, RatingMeter } from "../../components/ui/Rating";
import { MatchTable } from "./MatchTable";

/** How many matches fit beside the rest. The tab has them all. */
const LAST = 3;

interface OverviewProps {
  readonly player: PlayerPage;
  /** Shows another tab. */
  readonly onOpen: (tab: string) => void;
}

/** The state of a player at a glance. */
export function Overview({ player, onOpen }: OverviewProps) {
  const { l10n } = useLocalization();
  const { own, form, best_skills: best, matches } = player;
  const all = (tab: string, label: string) => ({ label, onOpen: () => onOpen(tab) });
  const now = [
    ...(own
      ? [{ name: l10n.getString("player-morale"), value: <Morale level={own.morale} showWord /> }]
      : []),
    {
      name: l10n.getString("player-form"),
      value: form ? <Form level={form} showWord /> : l10n.getString("player-matches-none"),
    },
  ];
  return (
    <>
      <Card title={l10n.getString("player-now")}>
        <Facts facts={now} />
      </Card>
      <div className="grid items-start gap-4 @4xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
        <Card
          title={l10n.getString("player-last-matches")}
          {...(matches.length > LAST && {
            part: all("matches", l10n.getString("player-all-matches")),
          })}
        >
          <MatchTable player={player} matches={matches.slice(0, LAST)} />
        </Card>
        <div className="flex min-w-0 flex-col gap-4">
          <Card
            title={l10n.getString("player-best-skills")}
            part={all("skills", l10n.getString("player-all-skills"))}
          >
            <Best skills={best} />
          </Card>
          <Card
            title={l10n.getString("player-personality")}
            {...(own && { part: all("talks", l10n.getString("player-talks")) })}
          >
            <Known player={player} trust={own?.trust} />
          </Card>
        </div>
      </div>
    </>
  );
}

function Best({ skills }: { readonly skills: readonly SkillLine[] }) {
  const { l10n } = useLocalization();
  return (
    <ul className="grid grid-cols-[repeat(auto-fit,minmax(min(100%,9rem),1fr))] gap-x-6 gap-y-3">
      {skills.map(({ skill, rating }) => (
        <li key={skill}>
          <div className="flex flex-wrap justify-between gap-x-3">
            <span className="min-w-0 break-words">{l10n.getString("skill-name", { skill })}</span>{" "}
            <Rating rating={rating} />
          </div>
          <RatingMeter rating={rating} />
        </li>
      ))}
    </ul>
  );
}
