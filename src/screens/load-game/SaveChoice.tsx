// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { type ReactLocalization, useLocalization } from "@fluent/react";
import { useState } from "react";
import { Button } from "../../components/ui/Button";
import { ChoiceCards } from "../../components/ui/ChoiceCards";
import { Icon } from "../../components/ui/Icon";
import { gameDay, pastTime } from "../../lib/dates";
import { type Group, type Row, rowName } from "./groups";

interface SaveChoiceProps {
  readonly group: Group;
  readonly row: Row;
  readonly onChange: (id: string) => void;
  readonly onRename: () => void;
  readonly onDelete: () => void;
}

/** The saves of a career, and what the user can do with the chosen one. */
export function SaveChoice({ group, row, onChange, onRename, onDelete }: SaveChoiceProps) {
  const { l10n } = useLocalization();
  return (
    <>
      <h2 className="font-semibold text-card">{l10n.getString("save-saves")}</h2>
      <ChoiceCards
        label={l10n.getString("save-saves")}
        value={row.id}
        options={group.rows.map((one) => cardOf(l10n, one))}
        onChange={onChange}
      />
      {/* It is always here, because screen readers only announce changes inside it. */}
      <div aria-live="polite">
        {row.problem !== undefined && <BrokenDetails key={row.id} detail={row.problem} />}
      </div>
      <div className="flex flex-wrap gap-x-1">
        {row.save && (
          <Button
            kind="quiet"
            icon="edit"
            label={l10n.getString("save-rename")}
            onPress={onRename}
          />
        )}
        <Button
          kind="quiet"
          icon="delete"
          label={l10n.getString("save-delete")}
          onPress={onDelete}
        />
      </div>
    </>
  );
}

function cardOf(l10n: ReactLocalization, row: Row) {
  const { id, save, problem } = row;
  return {
    value: id,
    picture: <Icon name={save?.title === "automatic" ? "automatic" : "save"} />,
    title: rowName(l10n, row),
    ...(save && { aside: l10n.getString("save-made", pastTime(save.made)) }),
    children: (
      <>
        {save && (
          <span className="block text-muted first-letter:uppercase">
            {l10n.getString("save-day", { day: gameDay(save.today) })}
          </span>
        )}
        {problem !== undefined && (
          <span className="flex items-start gap-2 pt-1 text-danger">
            <Icon name="warning" />
            {l10n.getString("save-broken")}
          </span>
        )}
      </>
    ),
  };
}

function BrokenDetails({ detail }: { readonly detail: string }) {
  const { l10n } = useLocalization();
  const [isCopied, setCopied] = useState<boolean>();
  const copy = () =>
    navigator.clipboard.writeText(detail).then(
      () => setCopied(true),
      () => setCopied(false),
    );
  return (
    <div className="flex flex-col items-start gap-2 border border-divider p-4">
      <p>{l10n.getString("save-broken-help")}</p>
      <p lang="en" className="w-full select-text break-words text-muted">
        {detail}
      </p>
      <Button kind="quiet" icon="copy" label={l10n.getString("save-copy")} onPress={copy} />
      {isCopied !== undefined && (
        <p className="text-muted">
          {isCopied ? l10n.getString("save-copied") : l10n.getString("save-not-copied")}
        </p>
      )}
    </div>
  );
}
