// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import type { PlayerPage, SkillLine } from "../../bindings";
import { mobaRole } from "../../components/mobaRole";
import { Card } from "../../components/ui/Card";
import { DataTable } from "../../components/ui/DataTable";
import { Rating, RatingMeter } from "../../components/ui/Rating";

/** Every skill of a player, and how much it counts in their role. */
export function Skills({ player }: { readonly player: PlayerPage }) {
  const { l10n } = useLocalization();
  const role = mobaRole(l10n, player.role).word;
  return (
    <>
      {!player.own && <p className="text-muted">{l10n.getString("player-ranges")}</p>}
      <div className="grid items-start gap-4 @4xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
        <SkillCard
          title={l10n.getString("player-moba-skills")}
          role={role}
          skills={player.moba_skills}
        />
        <SkillCard
          title={l10n.getString("player-general-skills")}
          role={role}
          skills={player.general_skills}
        />
      </div>
    </>
  );
}

interface SkillCardProps {
  readonly title: string;
  readonly role: string;
  readonly skills: readonly SkillLine[];
}

function SkillCard({ title, role, skills }: SkillCardProps) {
  const { l10n } = useLocalization();
  const name = ({ skill }: SkillLine) => l10n.getString("skill-name", { skill });
  const rating = ({ rating: known }: SkillLine) => (
    <span className="flex items-center gap-3">
      <RatingMeter rating={known} />
      <span className="min-w-12 text-end">
        <Rating rating={known} />
      </span>
    </span>
  );
  const counts = (line: SkillLine) => l10n.getString("skill-counts", { counts: line.counts });
  const countsFor = l10n.getString("skill-counts-for", { role });
  return (
    <Card title={title}>
      <DataTable
        isSmall
        label={title}
        rows={skills}
        keyOf={({ skill }) => skill}
        columns={[
          { name: l10n.getString("skill"), cell: name },
          { name: l10n.getString("skill-now"), cell: rating },
          { name: countsFor, cell: counts },
        ]}
        compact={(line) => (
          <div className="flex flex-col">
            <span className="break-words font-semibold">{name(line)}</span>
            {rating(line)}
            <span className="flex flex-wrap justify-between gap-x-3 text-muted">
              <span className="min-w-0 break-words">{countsFor}</span> <span>{counts(line)}</span>
            </span>
          </div>
        )}
      />
    </Card>
  );
}
