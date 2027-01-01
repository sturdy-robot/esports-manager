// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import type { SavedCareer } from "../../bindings";
import { ChoiceCards } from "../../components/ui/ChoiceCards";
import { Crest } from "../../components/ui/Crest";
import { Field } from "../../components/ui/Field";
import { Icon } from "../../components/ui/Icon";
import { Select } from "../../components/ui/Select";
import { worldName } from "../../components/worldWords";
import type { Group } from "./groups";

interface CareerChoiceProps {
  readonly groups: readonly Group[];
  readonly group: Group;
  readonly onChange: (id: string) => void;
}

/** Cards where there is room for them, and a list that opens in a small window. */
export function CareerChoice({ groups, group, onChange }: CareerChoiceProps) {
  const { l10n } = useLocalization();
  const cards = groups.map((one) => {
    const { title, about, lines } = wordsOf(l10n, one);
    return {
      value: one.id,
      picture: <GroupPicture group={one} />,
      title,
      children: [about, ...lines].map((line) => (
        <span key={line} className="block text-muted">
          {line}
        </span>
      )),
    };
  });
  const options = groups.map((one) => {
    const { title, about } = wordsOf(l10n, one);
    return {
      value: one.id,
      label: l10n.getString("save-career-name", { team: title, coach: about }),
      picture: <GroupPicture group={one} isSmall />,
    };
  });
  return (
    <>
      <div className="flex flex-col gap-2 max-md:hidden">
        <h2 className="font-semibold text-card">{l10n.getString("save-careers")}</h2>
        <ChoiceCards
          label={l10n.getString("save-careers")}
          value={group.id}
          options={cards}
          onChange={onChange}
        />
      </div>
      <div className="flex flex-col gap-2 md:hidden">
        <Field label={l10n.getString("save-career")}>
          {(words) => (
            <Select words={words} value={group.id} options={options} onChange={onChange} />
          )}
        </Field>
        {wordsOf(l10n, group).lines.map((line) => (
          <p key={line} className="break-words text-muted">
            {line}
          </p>
        ))}
      </div>
    </>
  );
}

interface GroupWords {
  readonly title: string;
  readonly about: string;
  readonly lines: readonly string[];
}

function wordsOf(l10n: ReactLocalization, { career, rows }: Group): GroupWords {
  if (!career) {
    return {
      title: l10n.getString("saves-unreadable"),
      about: l10n.getString("saves-files", { count: rows.length }),
      lines: [l10n.getString("saves-unreadable-help")],
    };
  }
  return {
    title: career.team.name,
    about: career.coach,
    lines: career.world.map((part) => worldLine(l10n, part)),
  };
}

function worldLine(l10n: ReactLocalization, part: SavedCareer["world"][number]): string {
  const words = { title: worldName(l10n, part), version: part.version };
  return part.is_installed
    ? l10n.getString("world-package", words)
    : l10n.getString("save-world-missing", words);
}

function GroupPicture({
  group: { career },
  isSmall = false,
}: {
  readonly group: Group;
  readonly isSmall?: boolean;
}) {
  if (career) {
    return <Crest logo={career.team.logo} size={isSmall ? "small" : "normal"} />;
  }
  return (
    <span
      className={`grid shrink-0 place-items-center border border-control ${isSmall ? "size-8" : "size-10"}`}
    >
      <Icon name="warning" />
    </span>
  );
}
